# How to make a Loopzy video
Run `bash setup.sh`, then work in /home/claude/g. Files:
- `script.py`: the story, list L, one entry per line: id, voice (n = narrator Milo, b = boy, m = mom, o = old man), text, pause after. `tts.py` turns it into voice.wav and lines.json (narrator = free Kokoro voice am_adam slowed and then sped up 1.38x with the pitch; keep it). It speaks 3.6-3.8 words a second, so 38 s needs about 130 words.
- `mood.py`: music for the story: bpm, chords, quiet windows (stop = silence, air = soft), pads, risers, wind. `audio.py` holds the sounds; sfx names: drop hit whoosh siren boing bark bark2 moo whale drip squish pling thud bell rumble slide quack quackL quackG honk chomp pop creak crash gasp shine.
- `top.js`: 3D helpers and characters (OUT); faces: happy shock sad flat smug shut brave. `world.js`: town, room, kitchen, cloud; skies night dusk day dawn cloud, plus in (indoors) and in2 (indoors, dawn outside).
- `places2.js`: sky (balloon houses, melting street gooS), slide, mroom (Milo's bedroom with window and closet), bakery with cake, class; whale bus, paper plane, ducks (flock, bigDuck), goose, crack, popcorn cart, feathers.
- `kit.js`: camera C(), pop words P(), sfx(). `shots.js`: the shots of ONE story. `engine.js`: draws the frame and captions. New props must be added with xp() so they hide between shots.
- `old/NAME/` has shots.js, script.py and mood.py of earlier stories, as examples only.
- `asr.py out.wav 13`: speech check (wav only: first ffmpeg -i NAME.mp4 o.wav). `build.sh check`: test frames. `build.sh render NAME`: final video, about 10 minutes, run in the background.

Story rules
- "In my town, ..." plus one impossible rule that can be SEEN in the first second. 34-45 s (see What the numbers say), about 3.6 words a second, short plain sentences.
- Order: rule, 3-4 funny consequences, Milo's personal problem, he breaks the rule, danger, twist, last line loops into the first.
- For children: no death, blood, weapons, romance, brands, real people, dares or anything dangerous a child could copy at home.
- Original only: do not copy another creator's story, script, characters or voice. No Roblox logo or name.
- Every video needs a new rule, new places or props, new shots and new jokes. A reskin of the last one is not good enough: YouTube does not pay for templated videos.
- New shot about every 2 s. One person: camera 5-6 away, fov 38. Two people: x +-0.6, camera 7-8 away. Heads and hands inside the frame (portrait shows little width). Captions sit at y=1330, keep key action above.

Check before posting: look at the test frames AND chk.jpg, read the speech check, length, 1080x1920.

Captions: always include BOTH hashtags #fyp and #viral, on every platform (the user asked for this). Check for both before every post.

What the numbers say (updated 2026-12-31, update this when there is new data)
- Look at our own numbers first, every run: Windsor get_data, tiktok_organic, fields video_caption, video_views_count, video_average_time_watched, video_full_watched_rate, and video_view_retention_second with video_view_retention_percentage. Find the second where people leave and fix that in the next video. Few views = weak evidence.
- First two videos (about 200 views each): only 43-44% were left after 3 s, so the START matters most. Ducks: 17 s average, 19% finished. Melting town part 2: 10 s average, 9% finished, with a second big drop at 7-12 s where it stopped to explain part 1. So: no recap, no slow talking shot in the first 15 s, and prefer stand-alone stories. A "part 2" must work for someone who never saw part 1.
- First second: something impossible HAPPENS on screen (a transformation, a pop), with a face in the picture. Not just a street with the rule spoken over it. First sentence 8-9 words.
- New joke or change about every 2 s, and something bigger every 6-8 s. End on a twist that loops into the first line.
- What children 6-13 like (surveys): animals, gaming style worlds, music, story games, challenges, crafts. Food and animals are easy to see and funny without words. Many viewers have English as a second language: the picture must tell the joke alone.
- Thumbnails/first frame: bright, saturated, one big clear object, big short text.
- YouTube raises made-for-kids videos that show kindness, curiosity, imagination and life skills, and limits ones that are hard to follow, sensational, push buying things, or show bad behaviour as fun. So every story needs sense in it, and a small good choice by Milo (telling the truth, helping, saying sorry). Never trick children into watching: no fake promises, no "wait for the end", no begging for likes, follows or comments.

Picture quality (post.js)
- cinema() adds contact shadows, blurred background, glow and colour. In a shot set DOF=0 when something far away must be sharp, or DOF=.5 for half blur. FOCUS=distance moves the sharp area.
- Things that make it look detailed: grain and rim light (automatic on M() colours), food/costume heads with foodHead(person,'donut'|'pizza'|'broccoli'|'hotdog'|'gummy'), poof(k,x,y,z,size) for transformations, pack() for up to 240 running dogs, flock() for ducks, life() for clouds, birds and butterflies in the town by day.
- Rendering takes about 1.3 s a frame on 2 cores, so a 38 s video needs about 15 minutes.
