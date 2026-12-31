# How to make a Loopzy video
Run `bash setup.sh`, then work in /home/claude/g. Files:
- `script.py`: the story, list L, one entry per line: id, voice (n = narrator Milo, b = boy, m = mom, o = old man), text, pause after. `tts.py` turns it into voice.wav and lines.json (narrator = free Kokoro voice am_adam slowed and then sped up 1.38x with the pitch; keep it). It speaks 3.6-3.8 words a second, so 60 s needs about 220 words.
- `mood.py`: music for the story: bpm, chords, quiet windows (stop = silence, air = soft), pads, risers, wind. `audio.py` holds the sounds; sfx names: drop hit whoosh siren boing bark bark2 moo whale drip squish pling thud bell rumble slide quack quackL quackG honk chomp pop creak crash gasp shine.
- `top.js`: 3D helpers and characters (OUT); faces: happy shock sad flat smug shut brave. `world.js`: town, room, kitchen, cloud; skies night dusk day dawn cloud, plus in (indoors) and in2 (indoors, dawn outside).
- `places2.js`: sky (balloon houses, melting street gooS), slide, mroom (Milo's bedroom with window and closet), bakery with cake, class; whale bus, paper plane, ducks (flock, bigDuck), goose, crack, popcorn cart, feathers.
- `kit.js`: camera C(), pop words P(), sfx(). `shots.js`: the shots of ONE story. `engine.js`: draws the frame and captions. New props must be added with xp() so they hide between shots.
- `old/NAME/` has shots.js, script.py and mood.py of earlier stories, as examples only.
- `asr.py out.wav 13`: speech check (wav only: first ffmpeg -i NAME.mp4 o.wav). `build.sh check`: test frames. `build.sh render NAME`: final video, about 10 minutes, run in the background.

Story rules
- "In my town, ..." plus one impossible rule that can be SEEN in the first second. 58-70 s, about 3.4 words a second, short plain sentences.
- Order: rule, 3-4 funny consequences, Milo's personal problem, he breaks the rule, danger, twist, last line loops into the first.
- For children: no death, blood, weapons, romance, brands, real people, dares or anything dangerous a child could copy at home.
- Original only: do not copy another creator's story, script, characters or voice. No Roblox logo or name.
- Every video needs a new rule, new places or props, new shots and new jokes. A reskin of the last one is not good enough: YouTube does not pay for templated videos.
- New shot about every 2 s. One person: camera 5-6 away, fov 38. Two people: x +-0.6, camera 7-8 away. Heads and hands inside the frame (portrait shows little width). Captions sit at y=1330, keep key action above.

Check before posting: look at the test frames AND chk.jpg, read the speech check, length, 1080x1920.

Captions: always include the hashtag #fyp, on every platform (the user asked for this).
