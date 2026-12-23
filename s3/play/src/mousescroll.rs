//! `--mouse-scroll`: the middle button drags the map and the wheel scrolls it. The game knows neither: a middle drag is handed to it as
//! its own right-button drag, a wheel notch as arrow keys. This file only decides (no SDL, no game memory: time and the game's state are
//! passed in), `App` carries it out.
//!
//! The difficulty is the end of a drag. The game takes a right button that was held for less than `CLICK` units of its own clock for a
//! click, and a right click orders the selected settlers about. So the game's button stays down after the real one was let go, until the
//! game's clock is past that; the pointer and the clicks of that moment are kept back and handed over afterwards.

use std::collections::VecDeque;
use std::time::Duration;

/// Game pixels the pointer has to move with the middle button down before it is a drag.
const THRESHOLD: i32 = 4;
/// The game's clock goes up by 4 with every step (64 ms at normal speed); held for less than 15 is a click. One step to spare.
const HELD: i32 = 15 + 4;
/// Frames of the game that have to pass as well, so that it has seen the press.
const FRAMES: u32 = 3;
/// While the game is paused its clock stands still and it takes no clicks: time has to do.
const MIN_TIME: Duration = Duration::from_millis(320);
/// The button is never kept down longer than this after it was let go.
const MAX_WAIT: Duration = Duration::from_secs(3);
/// Between two clicks that were kept back: the game's buttons want to see the pointer before the press.
const REPLAY_FRAMES: u32 = 2;
const REPLAY_TIME: Duration = Duration::from_millis(40);

/// Arrow keys per wheel notch. One is 40 map pixels at the game's normal scroll speed.
pub const KEYS_PER_NOTCH: f32 = 3.0;

pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 2;
pub const MIDDLE: u32 = 0x10;

pub const VK_LEFT: u8 = 0x25;
pub const VK_UP: u8 = 0x26;
pub const VK_RIGHT: u8 = 0x27;
pub const VK_DOWN: u8 = 0x28;

/// What the game was seen to be doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Game {
    /// A map is on the screen (its frame loop ran just now).
    pub live: bool,
    pub paused: bool,
    /// The line for a chat message is open; it takes the arrow keys.
    pub chat: bool,
    /// The registry's `ScrollMode`: other than 0 the right button does not drag the map.
    pub scroll_mode: u32,
    /// Frames so far, the game's clock, and its clock when it last saw the right button go down.
    pub frames: u32,
    pub clock: i32,
    pub pressed_at: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// The right button goes down for the game and the pointer is grabbed.
    Press,
    /// The pointer is let go; the game's button stays down.
    Ungrab,
    /// The pointer is grabbed again; the game's button is still down.
    Grab,
    /// The right button goes up for the game.
    Release,
    /// The game's pointer goes here, without that counting as a movement of the mouse.
    Place(i32, i32),
    /// A button as if it had just been pressed or let go.
    Button(u32, bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    /// The middle button is down and the pointer has not moved enough yet.
    Armed(i32, i32),
    Drag,
    /// The middle button is up, the game's right button still down.
    Wait { let_go: Duration },
    /// The clicks kept back meanwhile are handed over one by one.
    Replay { after_frame: u32, after: Duration },
}

pub struct Drag {
    phase: Phase,
    /// When the game's button went down: time, frame and clock.
    began: (Duration, u32, i32),
    /// Buttons whose press was kept from the game: their release is too.
    ignored: u32,
    /// The middle button's press was passed on as it is.
    passed: bool,
    kept: VecDeque<(u32, bool, i32, i32)>,
    pointer: Option<(i32, i32)>,
    /// The middle button went down again (there) before the last drag was over.
    again: Option<(i32, i32)>,
}

impl Drag {
    pub fn new() -> Drag {
        Drag { phase: Phase::Idle, began: (Duration::ZERO, 0, 0), ignored: 0, passed: false, kept: VecDeque::new(), pointer: None, again: None }
    }

    /// The game's right button is down because of the middle one.
    pub fn holds_right(&self) -> bool {
        matches!(self.phase, Phase::Drag | Phase::Wait { .. })
    }

    /// Where the pointer is while the game is not told.
    pub fn pointer(&self) -> Option<(i32, i32)> {
        self.pointer
    }

    /// A button; `held` are those the game has down. False: it is passed on as ever.
    pub fn button(&mut self, bit: u32, down: bool, at: (i32, i32), held: u32, game: &Game) -> bool {
        if !down && self.ignored & bit != 0 {
            self.ignored &= !bit;
            return true;
        }
        match self.phase {
            Phase::Wait { .. } | Phase::Replay { .. } => {
                self.pointer = Some(at);
                if bit == MIDDLE {
                    self.again = down.then_some(at);
                } else {
                    self.kept.push_back((bit, down, at.0, at.1));
                }
                true
            }
            Phase::Drag => {
                if bit != MIDDLE {
                    if down {
                        self.ignored |= bit;
                        return true;
                    }
                    return false;
                }
                true
            }
            Phase::Armed(..) if bit == MIDDLE => {
                if !down {
                    self.phase = Phase::Idle;
                }
                true
            }
            Phase::Armed(..) => {
                // Another button: no drag, and the middle button's release is of no interest.
                self.phase = Phase::Idle;
                self.ignored |= MIDDLE;
                false
            }
            Phase::Idle => {
                if bit != MIDDLE {
                    return false;
                }
                if !down {
                    return !std::mem::take(&mut self.passed);
                }
                if !game.live || game.scroll_mode != 0 {
                    self.passed = true;
                    return false;
                }
                if held != 0 {
                    self.ignored |= MIDDLE;
                } else {
                    self.phase = Phase::Armed(at.0, at.1);
                }
                true
            }
        }
    }

    /// The middle button was let go during a drag (`button` has taken the event).
    pub fn let_go(&mut self, now: Duration) -> Vec<Act> {
        if self.phase != Phase::Drag {
            return Vec::new();
        }
        self.phase = Phase::Wait { let_go: now };
        self.pointer = None;
        vec![Act::Ungrab]
    }

    /// The pointer moved. True: the game is not to hear of it (yet).
    pub fn motion(&mut self, at: (i32, i32), now: Duration, game: &Game) -> (bool, Vec<Act>) {
        match self.phase {
            Phase::Armed(x, y) if moved((x, y), at) && game.live && !game.paused && game.scroll_mode == 0 => {
                self.phase = Phase::Drag;
                self.began = (now, game.frames, game.clock);
                (true, vec![Act::Press])
            }
            Phase::Wait { .. } | Phase::Replay { .. } => {
                self.pointer = Some(at);
                // The next drag already: it goes on with the button the game still has down (unless a click comes first).
                if matches!(self.phase, Phase::Wait { .. }) && self.kept.is_empty() && self.again.is_some_and(|a| moved(a, at)) && !game.paused {
                    self.phase = Phase::Drag;
                    self.again = None;
                    return (true, vec![Act::Place(at.0, at.1), Act::Grab]);
                }
                (true, Vec::new())
            }
            _ => (false, Vec::new()),
        }
    }

    /// Another window has the focus: releases that happen now never arrive.
    pub fn focus_lost(&mut self, now: Duration) -> Vec<Act> {
        self.ignored = 0;
        self.passed = false;
        self.again = None;
        if let Phase::Armed(..) = self.phase {
            self.phase = Phase::Idle;
        }
        for bit in [LEFT, RIGHT] {
            if let Some(&(_, true, x, y)) = self.kept.iter().rev().find(|k| k.0 == bit) {
                self.kept.push_back((bit, false, x, y));
            }
        }
        // The game's button is not let go at once: after a short drag that would be a click.
        self.let_go(now)
    }

    fn held_long_enough(&self, let_go: Duration, now: Duration, game: &Game) -> bool {
        if now.saturating_sub(let_go) >= MAX_WAIT {
            return true;
        }
        if game.live && game.paused {
            return now.saturating_sub(self.began.0) >= MIN_TIME;
        }
        game.frames.wrapping_sub(self.began.1) >= FRAMES && game.clock.wrapping_sub(self.began.2.max(game.pressed_at)) >= HELD
    }

    pub fn tick(&mut self, now: Duration, game: &Game) -> Vec<Act> {
        let mut acts = Vec::new();
        match self.phase {
            Phase::Wait { let_go } if self.held_long_enough(let_go, now, game) => acts.push(Act::Release),
            Phase::Replay { after_frame, after } if now >= after && (!game.live || game.frames.wrapping_sub(after_frame) as i32 >= 0) => {
                if let Some((bit, down, ..)) = self.kept.pop_front() {
                    acts.push(Act::Button(bit, down));
                }
            }
            _ => return acts,
        }
        // Where the next one was, or the pointer is by now.
        if let Some(&(_, _, x, y)) = self.kept.front() {
            acts.push(Act::Place(x, y));
            self.phase = Phase::Replay { after_frame: game.frames.wrapping_add(REPLAY_FRAMES), after: now + REPLAY_TIME };
        } else {
            if let Some((x, y)) = self.pointer.take() {
                acts.push(Act::Place(x, y));
            }
            self.phase = self.again.take().map_or(Phase::Idle, |(x, y)| Phase::Armed(x, y));
        }
        acts
    }
}

fn moved(from: (i32, i32), to: (i32, i32)) -> bool {
    (to.0 - from.0).abs().max((to.1 - from.1).abs()) >= THRESHOLD
}

/// Wheel movement (fractions of a notch included) to arrow keys.
#[derive(Default)]
pub struct Wheel {
    rest: (f32, f32),
}

impl Wheel {
    /// `x` to the right and `y` up are positive; with Shift the wheel goes sideways (up is left).
    pub fn turn(&mut self, x: f32, y: f32, shift: bool) -> Vec<u8> {
        let (x, y) = if shift { (x - y, 0.0) } else { (x, y) };
        let mut keys = Vec::new();
        for (rest, by, less, more) in [(&mut self.rest.0, x, VK_LEFT, VK_RIGHT), (&mut self.rest.1, y, VK_DOWN, VK_UP)] {
            if by == 0.0 || !by.is_finite() {
                continue;
            }
            if *rest * by < 0.0 {
                *rest = 0.0; // the other way: at once, not after what was left over
            }
            *rest += by.clamp(-10.0, 10.0) * KEYS_PER_NOTCH;
            // Tenths of a notch do not add up exactly.
            let n = (*rest + 1e-3 * rest.signum()).trunc();
            *rest -= n;
            keys.extend(std::iter::repeat_n(if n < 0.0 { less } else { more }, n.abs() as usize));
        }
        keys
    }

    pub fn forget(&mut self) {
        self.rest = (0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// A game that runs at normal speed: a frame each 16 ms, 4 units each 64 ms; it saw the press at `pressed_at`.
    fn game(t: u64, pressed_at: i32) -> Game {
        Game { live: true, frames: (t / 16) as u32, clock: 1000 + (t / 64) as i32 * 4, pressed_at, ..Game::default() }
    }

    /// Middle button down and moved at `t`: the game has its right button down.
    fn dragging(t: u64) -> Drag {
        let mut d = Drag::new();
        assert!(d.button(MIDDLE, true, (100, 100), 0, &game(t, 0)));
        assert_eq!(d.motion((104, 100), ms(t), &game(t, 0)), (true, vec![Act::Press]));
        assert!(d.holds_right());
        d
    }

    fn let_go(d: &mut Drag, t: u64) {
        assert!(d.button(MIDDLE, false, (104, 100), RIGHT, &game(t, 1000)));
        assert_eq!(d.let_go(ms(t)), [Act::Ungrab]);
    }

    /// Ticks each millisecond up to `end`; (time, action).
    fn run(d: &mut Drag, from: u64, end: u64, pressed_at: i32) -> Vec<(u64, Act)> {
        (from..end).flat_map(|t| d.tick(ms(t), &game(t, pressed_at)).into_iter().map(move |a| (t, a))).collect()
    }

    #[test]
    fn a_middle_click_does_nothing() {
        let mut d = Drag::new();
        assert!(d.button(MIDDLE, true, (100, 100), 0, &game(0, 0)));
        assert_eq!(d.motion((103, 97), ms(5), &game(5, 0)), (false, vec![]));
        assert!(d.button(MIDDLE, false, (103, 97), 0, &game(50, 0)));
        assert_eq!(d.let_go(ms(50)), []);
        assert_eq!(run(&mut d, 50, 1000, 0), []);
    }

    #[test]
    fn a_short_drag_holds_the_game_s_button_until_it_is_no_click() {
        for start in 0..64 {
            let mut d = dragging(start);
            let_go(&mut d, start + 10);
            // The game sees the press a frame later, perhaps in its next step.
            let pressed_at = game(start + 16, 0).clock;
            let acts = run(&mut d, start + 10, 2000, pressed_at);
            assert_eq!(acts.len(), 1);
            assert_eq!(acts[0].1, Act::Release);
            assert!(game(acts[0].0, 0).clock - pressed_at >= 15, "{acts:?}");
            assert!(acts[0].0 - start <= 400, "{acts:?}");
        }
    }

    #[test]
    fn a_long_drag_ends_at_once() {
        let mut d = dragging(0);
        assert_eq!(run(&mut d, 0, 900, 1000), []);
        let_go(&mut d, 900);
        assert_eq!(d.tick(ms(900), &game(900, 1000)), [Act::Release]);
        assert!(!d.holds_right());
    }

    #[test]
    fn clicks_while_waiting_come_after_the_release_where_they_were_made() {
        let mut d = dragging(0);
        let_go(&mut d, 20);
        assert!(d.motion((200, 50), ms(40), &game(40, 1000)).0);
        assert!(d.button(LEFT, true, (200, 50), RIGHT, &game(50, 1000)));
        assert!(d.button(LEFT, false, (201, 50), RIGHT, &game(90, 1000)));
        assert!(d.motion((300, 60), ms(100), &game(100, 1000)).0);
        let acts: Vec<Act> = run(&mut d, 100, 2000, 1000).into_iter().map(|a| a.1).collect();
        use Act::*;
        assert_eq!(acts, [Release, Place(200, 50), Button(LEFT, true), Place(201, 50), Button(LEFT, false), Place(300, 60)]);
        assert!(!d.button(LEFT, true, (300, 60), 0, &game(2000, 1000)));
    }

    #[test]
    fn a_right_click_while_waiting_stays_a_click() {
        let mut d = dragging(0);
        let_go(&mut d, 20);
        assert!(d.button(RIGHT, true, (5, 5), RIGHT, &game(30, 1000)));
        assert!(d.button(RIGHT, false, (5, 5), RIGHT, &game(60, 1000)));
        let acts = run(&mut d, 60, 2000, 1000);
        let at = |a| acts.iter().find(|x| x.1 == a).unwrap().0;
        assert!(at(Act::Release) < at(Act::Button(RIGHT, true)));
        assert!(at(Act::Button(RIGHT, false)) - at(Act::Button(RIGHT, true)) < 128);
    }

    #[test]
    fn right_and_middle_exclude_each_other() {
        // Right first: the middle button is ignored.
        let mut d = Drag::new();
        assert!(!d.button(RIGHT, true, (0, 0), 0, &game(0, 0)));
        assert!(d.button(MIDDLE, true, (0, 0), RIGHT, &game(0, 0)));
        assert_eq!(d.motion((50, 0), ms(1), &game(1, 0)), (false, vec![]));
        assert!(d.button(MIDDLE, false, (0, 0), RIGHT, &game(0, 0)));
        assert!(!d.button(RIGHT, false, (0, 0), RIGHT, &game(0, 0)));
        // Middle drag first: the others are, even when let go after it.
        let mut d = dragging(0);
        assert!(d.button(RIGHT, true, (0, 0), RIGHT, &game(5, 1000)));
        let_go(&mut d, 900);
        assert!(d.button(RIGHT, false, (0, 0), RIGHT, &game(900, 1000)));
        assert_eq!(run(&mut d, 900, 1500, 1000), [(900, Act::Release)]);
        // Middle down but not moved: the right button wins.
        let mut d = Drag::new();
        assert!(d.button(MIDDLE, true, (0, 0), 0, &game(0, 0)));
        assert!(!d.button(RIGHT, true, (0, 0), 0, &game(0, 0)));
        assert_eq!(d.motion((50, 0), ms(1), &game(1, 0)), (false, vec![]));
        assert!(!d.button(RIGHT, false, (0, 0), RIGHT, &game(0, 0)));
        assert!(d.button(MIDDLE, false, (0, 0), 0, &game(0, 0)));
    }

    #[test]
    fn losing_the_focus_leaves_nothing_pressed_and_makes_no_click() {
        let mut d = dragging(0);
        assert_eq!(d.focus_lost(ms(10)), [Act::Ungrab]);
        let acts = run(&mut d, 10, 2000, 1000);
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].1, Act::Release);
        assert!(game(acts[0].0, 0).clock - 1000 >= 15);
        // A click kept back whose release will not arrive.
        let mut d = dragging(0);
        let_go(&mut d, 10);
        assert!(d.button(LEFT, true, (1, 1), RIGHT, &game(20, 1000)));
        assert_eq!(d.focus_lost(ms(30)), []);
        let acts = run(&mut d, 30, 2000, 1000);
        let buttons: Vec<Act> = acts.into_iter().map(|a| a.1).filter(|a| !matches!(a, Act::Place(..))).collect();
        assert_eq!(buttons, [Act::Release, Act::Button(LEFT, true), Act::Button(LEFT, false)]);
        // Only pressed: forgotten.
        let mut d = Drag::new();
        assert!(d.button(MIDDLE, true, (0, 0), 0, &game(0, 0)));
        assert_eq!(d.focus_lost(ms(1)), []);
        assert_eq!(d.motion((50, 0), ms(2), &game(2, 0)), (false, vec![]));
    }

    #[test]
    fn without_a_running_clock_time_decides() {
        let g = Game { live: true, paused: true, ..Game::default() };
        let mut d = dragging(0);
        let_go(&mut d, 10);
        assert_eq!(d.tick(ms(319), &g), []);
        assert_eq!(d.tick(ms(320), &g), [Act::Release]);
        // A clock that stands still for no known reason, or no map on the screen any more.
        for live in [true, false] {
            let mut d = dragging(0);
            let_go(&mut d, 10);
            let g = Game { live, clock: 1000, pressed_at: 1000, frames: 500, ..Game::default() };
            assert_eq!(d.tick(ms(3009), &g), []);
            assert_eq!(d.tick(ms(3010), &g), [Act::Release]);
        }
    }

    #[test]
    fn a_second_drag_goes_on_while_the_first_one_waits() {
        let mut d = dragging(0);
        let_go(&mut d, 20);
        assert!(d.button(MIDDLE, true, (104, 100), RIGHT, &game(40, 1000)));
        assert_eq!(d.motion((106, 100), ms(45), &game(45, 1000)), (true, vec![]));
        assert_eq!(d.motion((110, 100), ms(50), &game(50, 1000)), (true, vec![Act::Place(110, 100), Act::Grab]));
        assert_eq!(run(&mut d, 50, 600, 1000), []);
        let_go(&mut d, 600);
        assert_eq!(d.tick(ms(600), &game(600, 1000)), [Act::Release]);
        // Pressed while waiting, moved afterwards.
        let mut d = dragging(0);
        let_go(&mut d, 20);
        assert!(d.button(MIDDLE, true, (104, 100), RIGHT, &game(40, 1000)));
        assert_eq!(run(&mut d, 40, 600, 1000).last().unwrap().1, Act::Place(104, 100));
        assert_eq!(d.motion((110, 100), ms(601), &game(601, 1000)), (true, vec![Act::Press]));
        // Pressed and let go while waiting: nothing.
        let mut d = dragging(0);
        let_go(&mut d, 20);
        assert!(d.button(MIDDLE, true, (104, 100), RIGHT, &game(40, 1000)));
        assert!(d.button(MIDDLE, false, (104, 100), RIGHT, &game(60, 1000)));
        run(&mut d, 60, 600, 1000);
        assert_eq!(d.motion((150, 100), ms(601), &game(601, 1000)), (false, vec![]));
    }

    #[test]
    fn the_middle_button_is_left_alone_outside_a_map_and_with_scroll_mode_1() {
        for g in [Game::default(), Game { live: true, scroll_mode: 1, ..Game::default() }] {
            let mut d = Drag::new();
            assert!(!d.button(MIDDLE, true, (0, 0), 0, &g));
            assert_eq!(d.motion((50, 0), ms(1), &g), (false, vec![]));
            assert!(!d.button(MIDDLE, false, (0, 0), MIDDLE, &g));
        }
        // Paused: no drag, and no middle button either.
        let g = Game { live: true, paused: true, ..Game::default() };
        let mut d = Drag::new();
        assert!(d.button(MIDDLE, true, (0, 0), 0, &g));
        assert_eq!(d.motion((50, 0), ms(1), &g), (false, vec![]));
        assert!(d.button(MIDDLE, false, (0, 0), 0, &g));
    }

    #[test]
    fn the_wheel_adds_up_fractions() {
        let n = KEYS_PER_NOTCH as usize;
        let mut w = Wheel::default();
        assert_eq!(w.turn(0.0, 1.0, false), vec![VK_UP; n]);
        assert_eq!(w.turn(0.0, -2.0, false), vec![VK_DOWN; 2 * n]);
        let keys: Vec<u8> = (0..10).flat_map(|_| w.turn(0.0, 0.1, false)).collect();
        assert_eq!(keys, vec![VK_UP; n]);
        // What is left of one direction does not delay the other.
        assert!(w.turn(0.0, 0.3, false).is_empty());
        assert_eq!(w.turn(0.0, -1.0, false), vec![VK_DOWN; n]);
    }

    #[test]
    fn the_wheel_goes_sideways() {
        let n = KEYS_PER_NOTCH as usize;
        let mut w = Wheel::default();
        assert_eq!(w.turn(0.0, 1.0, true), vec![VK_LEFT; n]);
        assert_eq!(w.turn(0.0, -1.0, true), vec![VK_RIGHT; n]);
        assert_eq!(w.turn(1.0, 0.0, false), vec![VK_RIGHT; n]);
        assert_eq!(w.turn(-1.0, 0.0, true), vec![VK_LEFT; n]);
    }
}
