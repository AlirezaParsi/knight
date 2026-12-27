# knight

A small pixel art game that runs in the terminal. Made in Termux and tested there. Other terminals on Linux that show 24 bit colors should do too.

![The title, coins and a gem over a slime, a bat at night, and the knight with a shield by day](picture.png)

You run, and it gets faster. Jump over slimes, or land on them. Bats fly over you as long as you stay on the ground. Chests have a shield, a magnet for coins or wings for a second jump.

## Play

```
pkg install git rust
git clone https://github.com/AlirezaParsi/knight
cd knight
cargo run --release
```

`pkg` is Termux. Anywhere else you need git and Rust 1.85 or newer. The window has to be 40 letters wide and 21 lines high, bigger is nicer.

| | Running | In a menu |
|---|---|---|
| Tap, space | jump | choose |
| ↑ | jump | up |
| ↓ | drop down fast | down |
| ← → | back and forward | |
| Ctrl with ← → | a bigger step | |
| Home, End | all the way back or forward | |
| Enter, p | pause | choose, go on |
| Backspace, Esc | pause | back to the title |
| f | pictures a second: 60, 120, 144, 185, no limit | the same |
| q | quit | quit |

W, A, S and D work too. What your screen can show looks best, so 120 on a 120 Hz screen. No limit keeps one core of the phone busy and looks no smoother.

With <a href="https://github.com/AlirezaParsi/NextBoard"><img src="nextboard.svg" height="20" align="absmiddle" alt=""> NextBoard</a> the arrows on its Edit page are the controls. Select chooses and pauses too, from version 1.0.4 on, when "Select is Enter in Termux" is turned on in its settings.

The best score is kept in `~/.knight`.

## Tests

`cargo test --release` lets a computer player run 199 games of 100 seconds, and it has to get through all of them. `python3 test/keys.py` presses every key in the real game.

## License

Apache 2.0
