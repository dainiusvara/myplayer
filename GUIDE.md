# How to make a Loopzy video
Run `bash setup.sh`, then work in /home/claude/g. Files:
- `tts.py`: the list L is the script, one entry per line: id, voice (n = narrator Milo, b = boy), text, pause after. Writes voice.wav and lines.json. Narrator is the free Kokoro voice am_adam slowed and then sped up 1.38x with the pitch; keep it.
- `top.js`: 3D helpers and characters (OUT). `world.js`: places (town, room, kitchen, cloud) and props. `shots.js`: P() = big pop-up words, sfx() = sounds, `shots` = list of [start, place, sky, function] in time order. `audio.py`: music and sounds; it reads line ids from lines.json, so change its ids when the script changes.
- `asr.py out.wav 13`: speech check. `build.sh check`: test frames. `build.sh render NAME`: final video, about 10 minutes, run in the background.

Story rules
- "In my town, ..." plus one impossible rule that can be SEEN in the first second. 58-70 s, about 3.4 words a second, short plain sentences.
- Order: rule, 3-4 funny consequences, Milo's personal problem, he breaks the rule, danger, twist, last line loops into the first.
- For children: no death, blood, weapons, romance, brands, real people, dares or anything dangerous a child could copy at home.
- Original only: do not copy another creator's story, script, characters or voice. No Roblox logo or name.
- Every video needs a new rule, new places or props, new shots and new jokes. A reskin of the last one is not good enough: YouTube does not pay for templated videos.
- New shot about every 2 s. Heads and hands inside the frame (portrait shows little width). Captions sit at y=1330, keep key action above.

Check before posting: look at the test frames AND chk.jpg, read the speech check, length, 1080x1920.

Captions: always include the hashtag #fyp, on every platform (the user asked for this).
