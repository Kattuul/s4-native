//! Lifts the original binaries' functions to Rust, instruction by
//! instruction (see `s4/docs/lift.md`).

pub mod cases;
pub mod cfg;
pub mod eh;
pub mod emit;
pub mod pe;

use emit::{Ctx, Em, Unsupported};
use iced_x86::{ConditionCode, FlowControl, Formatter, Instruction, IntelFormatter, Mnemonic, OpKind, Register};
use std::collections::BTreeSet;
use std::fmt::Write;

pub fn text(ins: &Instruction) -> String {
    let mut f = IntelFormatter::new();
    let mut s = String::new();
    f.format(ins, &mut s);
    s
}

const HEADER: &str = "#![allow(unused_mut, unused_variables, unused_assignments, unused_parens, unreachable_code, unused_macros, unused_imports, unused_braces, non_snake_case, clippy::all)]\n\
use super::*;\n\
use s4_x86::{alu, Cpu, Fl};\n\
use s4_x86::fpu::Arith;\n\
use s4_x86::mmx;\n\
use s4_x86::string::{self, Rep};\n\
use s4_x87::{Constant, Value};\n\n";

pub fn header() -> &'static str {
    HEADER
}

pub fn fn_name(prefix: &str, addr: u32) -> String {
    format!("{prefix}{addr:08x}")
}

/// Rust source of one function.
pub fn lift_function(img: &pe::Image, fun: &cfg::Function, lifted: &BTreeSet<u32>, prefix: &str, imm_from: &std::collections::BTreeMap<u32, u32>, min_from: &std::collections::BTreeMap<u32, u32>, hooks: &BTreeSet<u32>) -> Result<(String, Vec<String>), Unsupported> {
    if !fun.problems.is_empty() {
        return Err(Unsupported(fun.problems.join("; ")));
    }
    // Functions with labels are re-entered at them by computed jumps from deeper in the stack (GuestJump), like catch continuations.
    let wrapped = fun.has_seh() || !cfg::setjmp_returns(img, fun).is_empty() || !fun.labels.is_empty();
    let cx = Ctx { img, fun, lifted, prefix, imm_from, min_from };
    let mut em = Em { cx: &cx, out: String::new(), disp: None };
    let name = fn_name(prefix, fun.entry);
    let mut body = String::new();
    let mut insns = fun.insns.values().peekable();
    let mut open = false;
    let mut gaps: Vec<String> = Vec::new();
    while let Some(ins) = insns.next() {
        let a = ins.ip() as u32;
        if fun.leaders.contains(&a) {
            if open {
                writeln!(em.out, "pc = {a:#x}; continue; }}").unwrap();
            }
            writeln!(em.out, "{a:#x} => {{").unwrap();
            open = true;
        } else if !open {
            // Code that nothing jumps to (an overlapping decoding): its own arm.
            writeln!(em.out, "{a:#x} => {{").unwrap();
            open = true;
        }
        if hooks.contains(&a) {
            // Inside the instruction's block, so it runs once whether control falls into the address or jumps to it.
            writeln!(em.out, "st!(); s4_x86::hook(c, {a:#x}); ld!();").unwrap();
        }
        let next = ins.next_ip() as u32;
        let mark = em.out.len();
        let terminated = if let Some(&slot) = imm_from.get(&a) {
            match em.imm_from(ins, slot) {
                Ok(true) => false,
                Ok(false) => panic!("--imm-from at {a:#x}: {} has no immediate operand to replace", text(ins)),
                Err(e) => panic!("--imm-from at {a:#x}: {}: {}", text(ins), e.0),
            }
        } else if let Some(&slot) = min_from.get(&a) {
            match em.min_from(ins, slot) {
                Ok(true) => false,
                Ok(false) => panic!("--min-from at {a:#x}: {} is not a 32-bit load from memory", text(ins)),
                Err(e) => panic!("--min-from at {a:#x}: {}: {}", text(ins), e.0),
            }
        } else {
            match terminator(&mut em, ins, fun) {
                Ok(t) => t,
                Err(e) => {
                    // An instruction we cannot lift becomes a trap that fires only if it is executed.
                    em.out.truncate(mark);
                    gaps.push(format!("{:08x} {}: {}", ins.ip(), text(ins), e.0));
                    writeln!(em.out, "// {:08x} {}\npanic!(\"lift gap: {} at {:#x}\");", ins.ip(), text(ins), text(ins).replace('"', "'"), ins.ip()).unwrap();
                    true
                }
            }
        };
        if terminated {
            writeln!(em.out, "}}").unwrap();
            open = false;
        } else if insns.peek().map(|n| n.ip() as u32 != next).unwrap_or(true) {
            // The following code was never reached (or is another block
            // start that falls off the decoded part).
            if fun.insns.contains_key(&next) {
                // Decoded by another instruction stream that overlaps this one.
                writeln!(em.out, "pc = {next:#x}; continue; }}").unwrap();
            } else {
                writeln!(em.out, "panic!(\"fell off the decoded code at {next:#x}\"); }}").unwrap();
            }
            open = false;
        }
    }
    if open {
        writeln!(em.out, "panic!(\"fell off the end\"); }}").unwrap();
    }
    write!(
        body,
        "pub fn {name}(c: &mut Cpu) {{ {name}_at(c, {entry:#x}); }}\n\n\
         /// Runs the function from the block that starts at `pc0` (its entry, or any other block start).\n\
         pub fn {name}_at(c: &mut Cpu, pc0: u32) {{\n\
         let m = c.mem;\n\
         let (mut eax, mut ecx, mut edx, mut ebx, mut esp, mut ebp, mut esi, mut edi) = (c.eax, c.ecx, c.edx, c.ebx, c.esp, c.ebp, c.esi, c.edi);\n\
         let mut fl = c.fl;\n\
         macro_rules! st {{ () => {{ c.eax = eax; c.ecx = ecx; c.edx = edx; c.ebx = ebx; c.esp = esp; c.ebp = ebp; c.esi = esi; c.edi = edi; c.fl = fl; }} }}\n\
         macro_rules! ld {{ () => {{ eax = c.eax; ecx = c.ecx; edx = c.edx; ebx = c.ebx; esp = c.esp; ebp = c.ebp; esi = c.esi; edi = c.edi; fl = c.fl; }} }}\n\
         let ra0 = m.r32(esp);\n\
         {trace_enter}\

         let mut pc: u32 = pc0;\n\
         {open}loop {{ match pc {{\n{blocks}\
         _ => unreachable!(\"pc {{pc:#x}}\"),\n\
         }} }}{close}\n}}\n\n",
        entry = fun.entry,
        open = if wrapped { "loop {\nlet r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {\n" } else { "" },
        close = if wrapped {
            let leaders: Vec<String> = fun.leaders.iter().map(|l| format!("{l:#x}")).collect();
            format!(
                "\n}}));\nmatch r {{\nOk(()) => return,\nErr(p) => match p.downcast::<s4_x86::GuestJump>() {{\nOk(j) if matches!(j.target, {}) => {{ ld!(); pc = j.target; }}\nOk(j) => std::panic::resume_unwind(j),\nErr(p) => std::panic::resume_unwind(p),\n}},\n}}\n}}",
                leaders.join(" | ")
            )
        } else {
            String::new()
        },
        trace_enter = if std::env::var_os("LIFT_TRACE_CALLS").is_some() { format!("eprintln!(\"enter {name} esp={{esp:#x}} ra={{ra0:#x}}\");\n") } else { String::new() },
        blocks = em.out
    )
    .unwrap();
    // Functions whose control flow cannot be mapped (a branch out of the lifted part, next to a lift gap)
    // keep the address dispatch, so they are still lifted and callable.
    let body = renumber_blocks(&body, fun.entry).unwrap_or(body);
    Ok((body, gaps))
}

/// Rewrites the `pc` state machine so that it matches dense block numbers instead of guest addresses.
/// A match over sparse addresses compiles to a chain of comparisons (every guest branch paid for it);
/// over `0..blocks` it is a jump table.
fn renumber_blocks(body: &str, entry: u32) -> Result<String, Unsupported> {
    use std::collections::HashMap;
    let mut index: HashMap<u32, u32> = HashMap::new();
    for line in body.lines() {
        if let Some(rest) = line.strip_suffix(" => {") {
            if let Ok(a) = u32::from_str_radix(rest.trim().trim_start_matches("0x"), 16) {
                let n = index.len() as u32;
                index.entry(a).or_insert(n);
            }
        }
    }
    if index.is_empty() {
        return Ok(body.to_string());
    }
    let mut arms: Vec<(u32, u32)> = index.iter().map(|(&a, &i)| (a, i)).collect();
    arms.sort_unstable();
    let arms = arms.iter().map(|(a, i)| format!("{a:#x} => {i}, ")).collect::<String>();
    let Some(&entry_index) = index.get(&entry) else { return Err(Unsupported(format!("entry {entry:#x} has no lifted block"))) };
    let mut out = String::with_capacity(body.len() + body.len() / 8);
    for line in body.lines() {
        // A block arm is the guest address alone (`0x… => {`); a jump-table arm has the assignment on the same line.
        if let Some(rest) = line.strip_suffix(" => {") {
            if let Ok(a) = u32::from_str_radix(rest.trim().trim_start_matches("0x"), 16) {
                out.push_str(&format!("{} => {{", index[&a]));
                out.push('\n');
                continue;
            }
        }
        if line == "let mut pc: u32 = pc0;" {
            // The entry is almost always the function's entry point: check it before the (rarely used) lookup.
            out.push_str(&format!("let mut pc: u32 = if pc0 == {entry:#x} {{ {entry_index} }} else {{ match pc0 {{ {arms}_ => unreachable!(\"block {{pc0:#x}}\") }} }};"));
            out.push('\n');
            continue;
        }
        if line.contains("pc = j.target;") {
            out.push_str(&line.replace("pc = j.target;", &format!("pc = match j.target {{ {arms}_ => unreachable!(\"block {{:#x}}\", j.target) }};")));
            out.push('\n');
            continue;
        }
        // Direct branches: the guest target address becomes its block number.
        let mut rewritten = String::new();
        let mut rest = line;
        while let Some(at) = rest.find("pc = 0x") {
            rewritten.push_str(&rest[..at]);
            let after = &rest[at + 7..];
            let Some(end) = after.find(';') else { return Err(Unsupported(format!("pc assignment without `;`: {line}"))); };
            let addr = u32::from_str_radix(&after[..end], 16).map_err(|e| Unsupported(format!("pc assignment {line}: {e}")))?;
            let Some(&i) = index.get(&addr) else { return Err(Unsupported(format!("jump to {addr:#x}, which has no lifted block"))); };
            rewritten.push_str(&format!("pc = {i}"));
            rest = &after[end..];
        }
        rewritten.push_str(rest);
        out.push_str(&rewritten);
        out.push('\n');
    }
    Ok(out)
}

/// A function body for one instruction, for the conformance tests: it loads
/// the state, runs the instruction's code and stores the state.
pub fn lift_single(name: &str, ins: &Instruction) -> Result<String, Unsupported> {
    let img = pe::Image::empty();
    let fun = cfg::Function { entry: 0, insns: Default::default(), leaders: Default::default(), tables: Default::default(), problems: Vec::new(), labels: Default::default() };
    let lifted = BTreeSet::new();
    let (imm_from, min_from) = Default::default();
    let cx = Ctx { img: &img, fun: &fun, lifted: &lifted, prefix: "f_", imm_from: &imm_from, min_from: &min_from };
    let mut em = Em { cx: &cx, out: String::new(), disp: Some("DISP.load(std::sync::atomic::Ordering::Relaxed)".into()) };
    em.insn(ins)?;
    Ok(format!(
        "pub fn {name}(c: &mut Cpu) {{\n\
         let m = c.mem;\n\
         let (mut eax, mut ecx, mut edx, mut ebx, mut esp, mut ebp, mut esi, mut edi) = (c.eax, c.ecx, c.edx, c.ebx, c.esp, c.ebp, c.esi, c.edi);\n\
         let mut fl = c.fl;\n\
         macro_rules! st {{ () => {{ c.eax = eax; c.ecx = ecx; c.edx = edx; c.ebx = ebx; c.esp = esp; c.ebp = ebp; c.esi = esi; c.edi = edi; c.fl = fl; }} }}\n\
         macro_rules! ld {{ () => {{ eax = c.eax; ecx = c.ecx; edx = c.edx; ebx = c.ebx; esp = c.esp; ebp = c.ebp; esi = c.esi; edi = c.edi; fl = c.fl; }} }}\n\
         {}\
         st!();\n}}\n\n",
        em.out
    ))
}

/// Emits `ins`; returns whether it ends the block (control never falls
/// through to the next instruction).
fn terminator(em: &mut Em, ins: &Instruction, fun: &cfg::Function) -> Result<bool, Unsupported> {
    use Mnemonic as M;
    let mn = ins.mnemonic();
    let mut line = |em: &mut Em, s: String| {
        em.out.push_str(&s);
        em.out.push('\n');
    };
    match ins.flow_control() {
        FlowControl::Next => {
            em.insn(ins)?;
            Ok(false)
        }
        FlowControl::Call => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            let t = ins.near_branch_target() as u32;
            let next = ins.next_ip() as u32;
            if t == next {
                line(em, format!("esp = esp.wrapping_sub(4); m.w32(esp, {next:#x});"));
            } else {
                line(em, format!("esp = esp.wrapping_sub(4); m.w32(esp, {next:#x});"));
                em.call(t);
            }
            Ok(false)
        }
        FlowControl::IndirectCall => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            line(em, "{".into());
            em.indirect_target(ins)?;
            let next = ins.next_ip() as u32;
            line(em, format!("esp = esp.wrapping_sub(4); m.w32(esp, {next:#x});"));
            line(em, "st!(); c.call(t); ld!();".into());
            line(em, "}".into());
            Ok(false)
        }
        FlowControl::ConditionalBranch => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            let t = ins.near_branch_target() as u32;
            let cond = match mn {
                M::Jecxz => "ecx == 0".to_string(),
                M::Loop => {
                    line(em, "ecx = ecx.wrapping_sub(1);".into());
                    "ecx != 0".to_string()
                }
                M::Loope => {
                    line(em, "ecx = ecx.wrapping_sub(1);".into());
                    "ecx != 0 && fl.zf".to_string()
                }
                M::Loopne => {
                    line(em, "ecx = ecx.wrapping_sub(1);".into());
                    "ecx != 0 && !fl.zf".to_string()
                }
                M::Jcxz => "(ecx & 0xffff) == 0".to_string(),
                _ => emit::cond(ins.condition_code()).to_string(),
            };
            line(em, format!("if {cond} {{ pc = {t:#x}; continue; }}"));
            // Falls through (the next instruction is a leader).
            Ok(false)
        }
        FlowControl::UnconditionalBranch => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            let t = ins.near_branch_target() as u32;
            if fun.leaders.contains(&t) {
                line(em, format!("pc = {t:#x}; continue;"));
            } else {
                em.tail_call(t);
            }
            Ok(true)
        }
        FlowControl::IndirectBranch => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            line(em, "{".into());
            em.indirect_target(ins)?;
            if let Some(ts) = fun.tables.get(&(ins.ip() as u32)) {
                line(em, "match t {".into());
                let uniq: BTreeSet<u32> = ts.iter().copied().collect();
                for t in uniq {
                    line(em, format!("{t:#x} => {{ pc = {t:#x}; continue; }}"));
                }
                line(em, "_ => { st!(); c.tail_jump(t); return; }".into());
                line(em, "}".into());
            } else if !fun.labels.is_empty() {
                // A computed jump to one of the function's own labels stays inside it.
                line(em, "match t {".into());
                for l in &fun.labels {
                    line(em, format!("{l:#x} => {{ pc = {l:#x}; continue; }}"));
                }
                line(em, "_ => { st!(); c.tail_jump(t); return; }".into());
                line(em, "}".into());
            } else {
                line(em, "st!(); c.tail_jump(t); return;".into());
            }
            line(em, "}".into());
            Ok(true)
        }
        FlowControl::Return => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            let n = if ins.op_count() == 1 { ins.immediate(0) as u32 } else { 0 };
            line(em, format!("assert_eq!(m.r32(esp), ra0, \"return address changed in {} at {:#x} (esp {{esp:#x}}, expected return to {{ra0:#x}})\"); esp = esp.wrapping_add({});", fn_name(em.cx.prefix, fun.entry), ins.ip(), 4 + n));
            line(em, "st!(); return;".into());
            Ok(true)
        }
        FlowControl::Exception | FlowControl::Interrupt | FlowControl::XbeginXabortXend => {
            line(em, format!("// {:08x} {}", ins.ip(), text(ins)));
            if matches!(mn, M::Int3 | M::Ud2 | M::Hlt | M::Int | M::Int1 | M::Into | M::Ud0 | M::Ud1) {
                line(em, format!("panic!(\"{} reached at {:#x}\");", mn_name(mn), ins.ip()));
                Ok(true)
            } else {
                Err(Unsupported(text(ins)))
            }
        }
    }
}

fn mn_name(m: Mnemonic) -> String {
    format!("{m:?}").to_lowercase()
}

impl Em<'_> {
    pub fn call(&mut self, target: u32) {
        let name = fn_name(self.cx.prefix, target);
        let s = if self.cx.lifted.contains(&target) { format!("st!(); {name}(c); ld!();\n") } else { format!("st!(); c.call({target:#x}); ld!();\n") };
        self.out.push_str(&s);
    }

    pub fn tail_call(&mut self, target: u32) {
        let name = fn_name(self.cx.prefix, target);
        let s = if self.cx.lifted.contains(&target) { format!("st!(); {name}(c); return;\n") } else { format!("st!(); c.call({target:#x}); return;\n") };
        self.out.push_str(&s);
    }

    /// `let t = <target>;` of an indirect call or jump.
    pub fn indirect_target(&mut self, ins: &Instruction) -> Result<(), Unsupported> {
        self.ea_pub(ins)?;
        let t = self.read_pub(ins, 0)?;
        writeln!(self.out, "let t: u32 = {t};").unwrap();
        Ok(())
    }
}

const _: Option<ConditionCode> = None;
const _: Option<OpKind> = None;
const _: Option<Register> = None;

#[cfg(test)]
mod tests {
    use super::*;

    /// A function body in the shape the generator produces: two blocks and the `pc` state machine.
    fn body() -> String {
        "let mut pc: u32 = pc0;\n\
         loop { match pc {\n\
         0x1000 => {\n\
         pc = 0x1008; continue; }\n\
         0x1008 => {\n\
         if fl.zf { pc = 0x1000; continue; }\n\
         pc = 0x1008; continue; }\n\
         _ => unreachable!(\"pc {pc:#x}\"),\n\
         } }\n"
            .into()
    }

    #[test]
    fn block_addresses_become_dense_numbers() {
        let out = renumber_blocks(&body(), 0x1000).unwrap();
        assert!(out.contains("0 => {"), "{out}");
        assert!(out.contains("1 => {"), "{out}");
        assert!(out.contains("pc = 0;"), "{out}");
        assert!(out.contains("pc = 1;"), "{out}");
        assert!(!out.contains("pc = 0x"), "address branches left: {out}");
        assert!(out.contains("if pc0 == 0x1000 { 0 }"), "entry shortcut: {out}");
    }

    #[test]
    fn an_unmapped_target_keeps_address_dispatch() {
        let src = body().replace("if fl.zf { pc = 0x1000; continue; }", "if fl.zf { pc = 0x2000; continue; }");
        assert!(renumber_blocks(&src, 0x1000).is_err());
    }
}

#[cfg(test)]
mod hook_tests {
    use super::*;

    /// xor eax, eax; L: inc eax; cmp eax, 3; jl L; ret (at 0x1000; L is 0x1002).
    const LOOP: [u8; 9] = [0x31, 0xc0, 0x40, 0x83, 0xf8, 0x03, 0x7c, 0xfa, 0xc3];

    fn lifted(hooks: &[u32]) -> String {
        let mut img = pe::Image::empty();
        img.sections.push(pe::Section { rva: 0x1000, vsize: LOOP.len() as u32, data: LOOP.to_vec(), flags: 0x2000_0000, name: ".text".into() });
        let entries = BTreeSet::from([0x1000]);
        let f = cfg::discover(&img, 0x1000, &entries);
        lift_function(&img, &f, &entries, "f_", &Default::default(), &Default::default(), &hooks.iter().copied().collect()).unwrap_or_else(|e| panic!("{}", e.0)).0
    }

    #[test]
    fn a_hook_is_one_line_in_front_of_its_instruction() {
        let plain = lifted(&[]);
        assert!(!plain.contains("hook"));
        // The entry, a jump target, an instruction in the middle of a block, and a jump.
        for a in [0x1000, 0x1002, 0x1003, 0x1006] {
            let line = format!("st!(); s4_x86::hook(c, {a:#x}); ld!();\n");
            let hooked = lifted(&[a]);
            assert_eq!(hooked.matches(&line).count(), 1, "{hooked}");
            assert_eq!(hooked.replace(&line, ""), plain);
        }
    }

    #[test]
    fn a_hook_on_a_jump_target_is_inside_the_target_block() {
        let hooked = lifted(&[0x1002]);
        let at = hooked.find("s4_x86::hook").unwrap();
        let before = hooked[..at].trim_end_matches("st!(); ").trim_end();
        assert!(before.ends_with("=> {"), "{hooked}");
    }
}
