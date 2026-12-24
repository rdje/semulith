# The method: from source to device contract

**1. Say what kind of source it is.** An implementation shows what one program does, not what every part must do. So each rule has the
authority `execution-environment`, and the unit claims no more.

**2. Read once, write in other words.** The licence of the files and the project's own rule ask for the same thing: the dossier states
behaviour, not code, and the model was written from the dossier.

**3. Write down every rule, and every silence.** Ten rules are what the source shows, and three say that it does not decide something.

**4. Predict before building.** The nine writes under `expectations/` were derived before the model existed.

**5. Test each promise both ways.** Each of the 13 rules has two checks in `crates/semulith-board/src/finisher/checks.rs`. The model has to pass
an examination, and a device that breaks this one rule has to fail the same examination.
