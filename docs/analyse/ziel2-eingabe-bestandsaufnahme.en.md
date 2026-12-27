# Goal 2 – Inventory of today's controls

[Deutsch](ziel2-eingabe-bestandsaufnahme.md) · **English**

**Evidence ID:** ZIEL2-EINGABE-STATIC-001 (proposal, not yet entered in `EVIDENZREGISTER.md`)

**State:** commit `56f3be4`, 2026-12-23

**Limit of the statements:** Reading of the source code, supplemented by a short manual game test on the same day (section 6.1). Everything without the mark **[T]** has not been checked in the game. No code was changed.

| Mark | Meaning |
|---|---|
| **[B]** evidenced | Stated in the source code, location given. Describes what the host *supplies*, not what the game makes of it. |
| **[D]** documented | Claim in the README, documentation or a code comment, not verified here. |
| **[E]** external | Information from a website, not checked in the game. |
| **[T]** tested | Observed in the game test or counted in the log of that test (section 6.1). Applies only to that run. |
| **[V]** presumed | Own conclusion. |

Short forms: `main.rs` = `s3/play/src/main.rs`, `keys.rs` = `s3/play/src/keys.rs`, `user32.rs`/`dinput.rs` = `s4/host/src/…`. Statements about SDL refer to the source code of SDL 3.4.18, the version of the crate in `Cargo.lock`. If linked against a system SDL, its version may differ.

## 1. Result

1. The front end knows almost no game functions. It translates keys and mouse into Windows input. Which key triggers which function is decided by `S3.EXE`. A complete assignment of functions can therefore **not** be evidenced from the repository.
2. The front end itself assigns only Alt+Enter for full screen. In addition it treats the right mouse button specially, because the camera depends on it.
3. All keys and mouse events run through `App::handle` (`main.rs:277-404`). An optional reassignment can start there without changing the game.
4. There are four deviations from the behaviour under Windows that should be checked in the game before any reassignment (section 5). On German keyboards, Y and Z arrive swapped as key presses. In the statistics menu this does no harm, because in the test both keys opened it.
5. Mouse wheel and middle button reach the game but triggered nothing in the test. That makes them the best candidates for new functions.

## 2. Input path

```text
Device → SDL3 → main loop (main.rs:962-977) → App::handle (main.rs:277)
   ├─ State:     set_key / set_cursor / add_mouse_delta   (user32.rs:104, 115, 123)
   └─ Message:   post_message → queue                     (user32.rs:85)

S3.EXE (own thread) can read through
   ├─ GetMessageA / PeekMessageA → DispatchMessageA → window procedure (user32.rs:379-385)
   ├─ GetAsyncKeyState / GetKeyState / GetCursorPos                    (user32.rs:403-410)
   └─ DirectInput: GetDeviceState / GetDeviceData                      (dinput.rs:126, 164)
```

| Step | Finding | Kind |
|---|---|---|
| Fetching | The front end waits at most 4 ms for SDL events and then processes all that are waiting (`main.rs:964-971`). | [B] |
| Two paths | Every key sets the key state and also sends a message (`main.rs:366`, `379`). A reassignment must treat both alike. | [B] |
| DirectInput | Forms its data from the same state tables (`dinput.rs:126-240`). It is not a separate device. | [B] |
| What S3 uses | According to comments, the right-drag camera of S3 reads the DirectInput buffer, two events at a time, triggered by `WM_MOUSEMOVE` (`dinput.rs:162-163`, `main.rs:307`). | [D] |
| Import | `dinput.dll` is missing from the static import directory of the EXE (`docs/analyse/ziel1-directdraw-scrollmode.md`, section 2.2). That suggests loading at run time. | [D] / [V] |
| Text | `TranslateMessage` does nothing (`user32.rs:381`). The front end generates `WM_CHAR` itself, from SDL text events (`main.rs:389-399`). Without text events, a substitute with US punctuation takes over (`main.rs:94-105`, `453-462`). | [B] |
| Mouse position | Window coordinates are converted to game pixels, taking borders and filter factor into account, and limited to the game picture (`main.rs:289-329`). | [B] |
| Loss of focus | Held mouse buttons and Shift, Ctrl and Alt are released (`main.rs:223-239`, `287`). For other keys, SDL itself sends release events (`SDL_keyboard.c:224`, `348-351`). | [B] |

## 3. Assignment

### 3.1 Evidenced in the code: mouse

| Input | What the game receives | Location | Effect in the game |
|---|---|---|---|
| Move | `WM_MOUSEMOVE`, cursor position | `main.rs:328-329` | Pointer |
| Left | `WM_LBUTTONDOWN/UP`, VK `0x01` | `main.rs:334` | open; [E] select |
| Right | `WM_RBUTTONDOWN/UP`, VK `0x02` | `main.rs:335` | open; [E] send units |
| Hold right and drag | Pointer is captured, cursor stands still, movement goes to the game as a DirectInput difference plus `WM_MOUSEMOVE` | `main.rs:242-258`, `300-312`, `346-348` | [D] camera (`main.rs:241`) |
| Middle | `WM_MBUTTONDOWN/UP`, VK `0x04` | `main.rs:336` | [T] none observed |
| Wheel vertical | `WM_MOUSEWHEEL`, 120 per notch, fractions possible | `main.rs:353-358` | [T] none observed |
| Wheel horizontal | nothing, `wheel.x` is not read | `main.rs:354` | none |
| Side buttons 4, 5 | nothing, discarded | `main.rs:337` | none |
| Double click | two normal clicks, no `WM_LBUTTONDBLCLK` | `main.rs:331-352` | open |
| Pointer at the edge of the screen | normal position | `main.rs:324` | [D] scrolling only with `ScrollMode` = 1, off by default according to the README (`s3/README.md:45-46`) |

Shift and Ctrl are also in the mouse messages (`main.rs:212-214`). Alt is visible only through the key state.

### 3.2 Evidenced in the code: keyboard

The mapping follows the **position** of the key on a US keyboard, not its label (`main.rs:361-365`, `keys.rs:3-104`).

| Keys (US position) | Windows code (VK) | DirectInput code | `keys.rs` | Peculiarity |
|---|---|---|---|---|
| A–Z | `0x41`–`0x5A` | present | 5–30 | Y and Z swapped on QWERTZ |
| 1–9, 0 | `0x31`–`0x39`, `0x30` | 2–10, 11 | 31–40 | |
| Enter, numeric keypad Enter | `0x0D` | 28 | 41, 85 | cannot be told apart; additionally `WM_CHAR` |
| Escape, Backspace, Tab | `0x1B`, `0x08`, `0x09` | 1, 14, 15 | 42–44 | additionally `WM_CHAR` (`main.rs:381-383`) |
| Space bar | `0x20` | 57 | 45 | |
| `-` `=` `[` `]` `\` | `0xBD` `0xBB` `0xDB` `0xDD` `0xDC` | 12, 13, 26, 27, 43 | 46–50 | on QWERTZ ß, ´, Ü, + and # |
| `;` `'` `` ` `` `,` `.` `/` | `0xBA` `0xDE` `0xC0` `0xBC` `0xBE` `0xBF` | 39, 40, 41, 51–53 | 51–56 | on QWERTZ Ö, Ä, ^, comma, full stop, - |
| Caps Lock | `0x14` | 58 | 57 | |
| F1–F12 | `0x70`–`0x7B` | 59–68, 87, 88 | 58–69 | |
| Pause | `0x13` | **none** | 70 | |
| Insert, Home, Page Up, Delete, End, Page Down | `0x2D` `0x24` `0x21` `0x2E` `0x23` `0x22` | 210, 199, 201, 211, 207, 209 | 71–76 | |
| Right, Left, Down, Up | `0x27` `0x25` `0x28` `0x26` | 205, 203, 208, 200 | 77–80 | |
| Numeric keypad `/` `*` `-` `+` `1`–`9` `0` `.` | `0x6F` `0x6A` `0x6D` `0x6B` `0x61`–`0x69` `0x60` `0x6E` | **none** | 81–84, 86–96 | always digits, even without Num Lock |
| Ctrl, Shift, Alt (left and right) | `0x11` `0x10` `0x12` | 29, 42, 56 | 97–102 | left and right cannot be told apart; AltGr counts as Alt |

Without a mapping in the main block and numeric keypad: Print Screen, Scroll Lock, Num Lock, the `< > |` key, the menu key and the Super keys. `< > |` can nevertheless arrive as a character (`WM_CHAR`).

### 3.3 The front end's own assignment

| Input | Function | Location |
|---|---|---|
| Alt+Enter | Switch between full screen and window. The key press additionally goes to the game as `WM_KEYDOWN`. | `main.rs:373-379` |
| Close window | `WM_CLOSE` to the game | `main.rs:284-286` |

### 3.4 Functions according to external sources, not checked in the game

**Everything here is [E]** and serves as a checklist. Sources: [SW] [StrategyWiki](https://strategywiki.org/wiki/The_Settlers_III/Controls), [MGW] [Magic Game World](https://www.magicgameworld.com/the-settlers-3-pc-controls-hotkeys/), [MP] [Mogelpower keycard](https://www.mogelpower.de/keycards/Die_Siedler_3_Keycard.pdf). For [MP] only a machine-read text was available, whose assignment of letters was unclear.

| Input | Function | Source |
|---|---|---|
| Q, W, E, R | Building menus: raw materials, food, military, settlement | SW, MGW |
| A, S, D, F | Goods menus: overview, tools/weapons, distribution, transport | SW, MGW |
| Z **or** Y, X, C, V | Settler menus: statistics, professions, recruitment, production | SW (MGW names only Z) |
| P | Pause | SW, MGW, MP |
| T | Show game time | SW |
| F1, F2, F3 | 640×480, 800×600, 1024×768 | SW, MGW, MP |
| F5, F6, Enter | Chat to all, chat to allies, open chat | MGW; F5 and F6 also MP |
| F12 or F9 | skip one minute; **contradiction:** SW and MP name F12, MGW F9 | SW, MP, MGW |
| `+`, `-` | Effects volume | MGW |
| Esc | Quit or give up | MGW, MP |
| Arrow keys | Scroll the map | MGW, MP |
| Alt+1–9, 1–9 | Form a group, select a group | MGW; MP names the additional key illegibly |
| Tab | cycle through selected groups | MGW |
| Left click; with Shift | select; add to the selection | MGW (without Shift also MP) |
| Alt+left; Ctrl+left | same type; all units | MGW, MP |
| Right click; with Ctrl | walk there; ignoring enemies on the way | MGW, MP |
| Shift+right; Alt+right | waypoints; patrol or start work | MGW, MP |

None of the summaries evaluated names the right-drag camera. For it there is only the evidence from the repository.

## 4. Settings of the game

| Setting | Finding | Kind |
|---|---|---|
| `ScrollMode` | 0 = edge scrolling off, 1 = on, in `~/.local/share/s3-native/registry.txt` (`s3/README.md:45-46`) | [D] |
| `ScrollMode`, static | The game permits only 0 and 1, otherwise 0 applies. Where the value takes effect is open (`docs/analyse/ziel1-directdraw-scrollmode.md`, sections 2.1 and 5). | [D] |
| `ScrollSpeed` | Named as a configuration field, effect open (ibid., section 5, point 8) | [D] |

A setting for key assignments does not occur in the repository. Whether the game itself has one is open.

## 5. Peculiarities before a reassignment

The deviating behaviour is in the code. Whether it causes trouble in the game is open in each case.

| No. | Peculiarity | Possible consequence [V] |
|---|---|---|
| A1 | **QWERTZ:** Letter codes follow the US position. The Z key supplies the code for Y and vice versa (`keys.rs:29-30`). `WM_CHAR`, by contrast, supplies the correct character. | [T] Swap confirmed in the log. Both keys open the statistics, so no consequence there. Still open for punctuation such as `+` and `-`. |
| A2 | **Key repeat:** While a key is held, repeated `WM_KEYDOWN` arrive whose repeat bit is missing (`main.rs:378-379`, `dinput.rs:308-313`). Windows sets this bit. | [T] Missing bit confirmed in the log. While P is held, the pause display flickers slightly. With the bit set it stayed calm. Correction in [PR 2](https://github.com/Kattuul/s4-native/pull/2). |
| A3 | **Alt combinations** arrive as `WM_KEYDOWN`, not as `WM_SYSKEYDOWN` (`main.rs:379`). | Alt+1–9 could behave differently from Windows. |
| A4 | **Numeric keypad and Pause** have no DirectInput code and no scan code (`dinput.rs:44-87`). | No function if the game reads the keyboard through DirectInput. [T] There was no sign of that in the test. |
| A5 | **Camera dragging** is converted to game pixels (`main.rs:294-306`). | With strong enlargement, for example to 4K, more mouse travel is needed for the same camera travel. |
| A6 | Alt+Enter also reaches the game (`main.rs:374-379`). | Could open the chat as a side effect. |

## 6. Clarification in the running game

### 6.1 Game test of 2026-12-23 [T]

Setup: Bazzite, German keyboard, `s3play` in a window with `--resolution keep`, `--filter scale2x`, without sound. According to timestamps, the build very probably comes from the code of `6045cce`; up to `56f3be4` only documentation commits followed. The log stays local.

| Input | Observation in the game | Log |
|---|---|---|
| Y and Z | Both open the settler statistics. | Label Z: VK `0x59` (Y), character `z`. Label Y: VK `0x5A` (Z), character `y`. |
| P | Toggles pause mode. Held for two seconds, "Spiel im Pause-Modus" (game in pause mode) flickers slightly. | One press with three repeats yielded `WM_KEYDOWN` four times, all without the repeat bit (earlier attempt in the same run). |
| Hold right and drag | The map moves cleanly, also with a unit selected. | Pressed and released 12 times, movement through DirectInput. `SetCursorPos` did not occur. |
| Mouse wheel | Nothing. | `WM_MOUSEWHEEL` delivered to the window procedure 71 times. |
| Middle button | Nothing. | `WM_MBUTTONDOWN` and `WM_MBUTTONUP` delivered 9 times each, also through DirectInput. |
| DirectInput | not applicable | Mouse data was read continuously, buffered keyboard data was not. |

Follow-up test with the correction from PR 2, same day:

| Input | Observation |
|---|---|
| Hold P for two seconds | Pause display stays calm. |
| Hold an arrow key | The map scrolls continuously. |
| Save menu: click on an empty slot | "Spiel gespeichert" (game saved) appears at once, without entering a name. |
| Save menu: R | The menu closes, the same with and without the correction. [V] R opens the building menu and replaces it. |

Not tested: other keys, groups, chat, Wayland versus X11. Whether the game evaluates key codes or characters does not follow from Y and Z: each of the two keys supplies one of the two characters and one of the two codes, and according to [SW] Z and Y are both valid anyway.

### 6.2 Open questions

Logging switches: `S4_INPUT_TRACE=1` (SDL events), `S4_MSG_TRACE=1` (messages to the window procedure), `S4_DI_TRACE=1` (buffered DirectInput data), `S4_HOST_TRACE=1` (host calls, very extensive).

| No. | Question | Procedure |
|---|---|---|
| L1 | Does the game read key codes or characters? Y and Z do not decide this (6.1). | On QWERTZ press `+` and `-` in the main block: does the effects volume change [E]? There, code and character differ. Test with sound. |
| L2 | Does the game query the keyboard unbuffered through DirectInput? Buffered reading did not occur in the test. | `S4_HOST_TRACE=1`, search for `GetDeviceState`. |
| L3 | Which functions from 3.4 are right in the GOG version? | Tick off the list one by one, comparing F9 and F12. |
| L4 | Do lists and menus react to the mouse wheel? | Test in lists, for example of saved games. |
| L5 | What does Alt+1–9 do (A3)? | Form and select a group, if possible comparing with the original under Windows. |
| L6 | From what distance does a right click become a drag? | Select a unit, click briefly, then drag a short and a long way. |
| L7 | Does text input work with the correction for A2? | Type in the chat and hold a key. |
| L8 | Effect of `ScrollMode` and `ScrollSpeed` | End the game, back up the registry file, change one value at a time. |
| L9 | Wayland and X11, window and full screen | Check camera dragging and releasing for each combination, with `SDL_VIDEODRIVER=wayland` or `x11`. |

`S4_AUTOKEY`, `S4_AUTOCLICK` and `S4_AUTODRAG` are suitable for repeatable tests of the game's reaction. But they bypass `App::handle` (`main.rs:465-518`, `585-622`) and therefore check neither key mapping nor reassignment.

## 7. Starting points

Everything here is a proposal; none of it has been implemented. According to `ROADMAP.md` and `AGENTS.md` the original controls stay the default.

| Plan | Starting point | To bear in mind |
|---|---|---|
| **Reassign keys** | Between `keys::vk` and `set_key` (`main.rs:365-366`) | Convert state, message and character together. Remember the mapping of a pressed key until it is released. Switch off while typing (for example in the chat); how to detect that is open. |
| **QWERTZ correction** | `keys::vk`, supplemented by the layout-dependent SDL keycode `ev.key.key` | Not needed in the statistics menu (6.1), therefore of lower priority. Only after L1. |
| **WASD camera** | Conversion to arrow keys at the same place | According to [E], W, A, S and D are already assigned to menus. |
| **Mouse buttons 4, 5 and wheel** | `main.rs:337` and `353-358` | Can be mapped to key presses. The wheel triggered nothing in the test; lists still to be checked (L4). |
| **Mouse gestures** | `SDL_EVENT_MOUSE_*` (`main.rs:289-352`) | The right button has two uses (order and camera). The middle button is the lower-risk candidate; it had no function in the test. |
| **Trackpad: two fingers** | `SDL_EVENT_MOUSE_WHEEL`, `wheel.x` and `wheel.y` (`main.rs:353`) | Arrives as a wheel. Could push the map through `add_mouse_delta` like an artificial right-drag. Telling it apart from a real mouse wheel is not trivial. |
| **Trackpad: pinch** | `SDL_EVENT_PINCH_*`, currently ignored (`main.rs:401`) | SDL 3.4.18 contains code for it under Wayland and X11. A zoom in the game is not evidenced. |
| **Touch** | `SDL_EVENT_FINGER_*`, currently ignored (`main.rs:401`) | One finger already acts as the left mouse button today, because SDL converts it [by default](https://wiki.libsdl.org/SDL3/SDL_HINT_TOUCH_MOUSE_EVENTS). For gestures of our own, switch off this conversion, otherwise input is doubled. Right click and camera are missing. |
| **Choosing the variant** | Next to the existing options (`main.rs:804-834`) | For example `--controls original\|modern`, default `original`. Stored in the launcher. |

**Recommended order:** first clarify L5 and L6 in the game, then a reassignment that can be switched off with tests of the pure mapping, and gestures and touch last.
