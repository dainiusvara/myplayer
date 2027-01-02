# How to make a Loopzy video
Run `bash setup.sh`, then work in /home/claude/g. Files:
- `script.py`: the story, list L, one entry per line: id, voice (n = narrator Milo, b = boy, m = mom, o = old man), text, pause after. `tts.py` turns it into voice.wav and lines.json (narrator = free Kokoro voice am_adam slowed and then settings in the fixed voice section). Speed: see the fixed voice section.
- `mood.py`: music for the story: bpm, chords, quiet windows (stop = silence, air = soft), pads, risers, wind. `audio.py` holds the sounds; sfx names: drop hit whoosh siren boing bark bark2 moo whale drip squish pling thud bell rumble slide quack quackL quackG honk chomp pop creak crash gasp shine.
- `top.js`: 3D helpers and characters (OUT); faces: happy shock sad flat smug shut brave. `world.js`: town, room, kitchen, cloud; skies night dusk day dawn cloud, plus in (indoors) and in2 (indoors, dawn outside).
- `places2.js`: sky (balloon houses, melting street gooS), slide, mroom (Milo's bedroom with window and closet), bakery with cake, class; whale bus, paper plane, ducks (flock, bigDuck), goose, crack, popcorn cart, feathers.
- `kit.js`: camera C(), pop words P(), sfx(). `shots.js`: the shots of ONE story. `engine.js`: draws the frame and captions. New props must be added with xp() so they hide between shots.
- `old/NAME/` has shots.js, script.py and mood.py of earlier stories, as examples only.
- `asr.py out.wav 13`: speech check (wav only: first ffmpeg -i NAME.mp4 o.wav). `build.sh check`: test frames. `build.sh render NAME`: final video, about 10 minutes, run in the background.

Story rules
- READ THE LAST SECTION FIRST (PLAN FROM 2 JAN 2027); it wins over this list.
- "In my town, ..." plus one impossible rule that can be SEEN in the first second. 34-45 s (see What the numbers say), about 3.6 words a second, short plain sentences.
- Order: rule, 3-4 funny consequences, Milo's personal problem, he breaks the rule, danger, twist, last line loops into the first.
- For children: no death, blood, weapons, romance, brands, real people, dares or anything dangerous a child could copy at home.
- Original only: do not copy another creator's story, script, characters or voice. No Roblox logo or name.
- Every video needs a new rule, new places or props, new shots and new jokes. A reskin of the last one is not good enough: YouTube does not pay for templated videos.
- New shot about every 2 s. One person: camera 5-6 away, fov 38. Two people: x +-0.6, camera 7-8 away. Heads and hands inside the frame (portrait shows little width). Captions sit at y=1330, keep key action above.

Check before posting: look at the test frames AND chk.jpg, read the speech check, length, 1080x1920.

Captions: always include BOTH hashtags #fyp and #viral, on every platform (the user asked for this). Check for both before every post. TikTok and Instagram allow at most 5 hashtags per post. Default set (all popular on TikTok, week to 2026-12-27): #fyp #viral #inthistown #storytime #animation. Only use tags that fit the video; no brand names such as other games. On YouTube start with #shorts.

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

What Dainius thinks (his own words count more than theory)
- 2026-12-31: the food video (cute, food puns, happy music) was "boring asf". He ticked every reason: story, not funny, too calm, voice or look. He picked the mystery "The door at 3 AM" as the next one.
- So: a mystery or real danger from the first second, a question the viewer must know the answer to, a scare that turns into a joke and a joke that turns into a scare, and a twist that changes the whole story. Dry jokes, not cute ones. Spooky is good, but no blood, no death, nothing a child could copy.
- Voice: livelier narrator (am_fenrir + am_puck) with acting: script.py takes a 5th value per line: sp speed, pt pitch, vol, room echo. Slow and quiet before a scare, loud and fast on the shock. Second voice d = deep voice behind the door.
- Cut every 0.8-1.5 s, use silence before a shock, then a loud hit. mood.py dark=1 gives sneaky music until "up". New sounds: boom thunder knock knockL rattle tock ghost drone heart shutter slidep mbark birds.
- Look: places3.js has the glowing door (doorSet), bedroom at night (sky nroom), photo, camera, fake dog, empty lot; faces scream and sus; shot flags FLASH, DARK, DOORF (door frame zoom) and VOID().

Update 2026-12-31 evening
- Dainius likes: this narrator voice, MORE emotion, more detail, memes (huss huss huss). He does not want the videos marked made for kids: write stories for everyone, teens included (memes, mystery, real feelings, dry jokes), so that setting is true. If a story is clearly made for small children, tell him instead of marking it wrong.
- Retention of every video so far: about 44% left after 3 s, whatever the story. New tests: (1) the meme sound from frame 0, (2) a real countdown on screen from frame 0 that ends inside the video. Compare them with the door story (57% at 2 s, 15% finished) before choosing the next style.
- Acting in script.py (only for voices other than n and s, see the fixed voice section): rng (melody, 1.35 normal, 1.7 excited), rise (semitones up or down over the line), trem (shiver, .2-.7 when scared or crying), breath=1 (gasp first), plus sp pt vol room. LEAD = seconds before the first line.
- Faces: joy cry fear strain huss added; gx gy = where the eyes look (-1..1); m = force the mouth 0/1/2. nob = no blink.
- places4.js: monster() with fur and a big eye, pit() broken street, peek() manhole eye, moonOpen(), library, tag() signs over heads, bedroom door door2() with light, suitcase, keys, helmet, gold2() sparkles. engine.js: HUD=[text,colour,size] big counter, SIL=true makes momc a silhouette. window.PHOTOMODE + snap.py makes photo.jpg, the picture on the photo prop.
- huss.wav is made by tts.py (own sound, never use another creator's audio); mood.py 'huss' says when it plays.
- A hug between a parent and a child: both look at the camera, child's head at the parent's chest, never face to face.
- Windsor trial: only 1 YouTube upload a day (resets 08:00 UTC). Never upgrade; upload the best video and report the rest.

Voice and music, fixed for EVERY video (Dainius, 2026-12-31: always the same music, voice as close as possible to the big "in this town" videos)
- Narrator n (Dainius chose this on 2 Jan 2027: the old one was too slow and sounded distorted): the free Kokoro voice am_adam with a little am_fenrir, pitch 1.10, speed 1.06, tone curve in voice_eq.json. Clean: tts.py does no pitch bending, shiver or saturation for n and s, so rng, rise and trem do nothing for them. Make feeling with words, sp (0.95-1.08, never slower), vol and pauses. Measured: 4.4 words a second inside a sentence, 3.5 with pauses, so about 75 words = 21-22 s. Pauses .2-.35 s, only before a shock .6-.95 s.
- Never clone or imitate the voice of a real person, and never use audio cut from another creator's video.
- Music: theme.wav, our own dark dreamy loop (theme.py makes it, setup.sh runs that). audio.py puts it under every video by itself, about 14.5 dB under the voice. mood.py still sets stop (silence before a shock) and up (louder part). Do not write new music per story.

Huss tone (measured by others on the original huge video, used here with our own synthetic voice and sound, never its audio, script or story)
- Voice k = deadpan narrator: flat, serious, never reacts, so the joke lands. Middle pitch about 166 Hz, about 3.4 words a second including the chants. Most sentences around 6 words, one long sentence near the end that turns the story.
- Chant: voice h, text "HUSS! HUSS! HUSS!" = one set of three in 1.2 s, like hard breathing in training. Use two sets right after the first sentence (at about 2 s) and after later story beats, one single set to close the video. Not on every beat of the whole video.
- Quiet music loop, music off once for a silent moment in the middle, then back.
- Use k + h for meme and comedy stories about effort or being the odd one out. Use n (calm narrator with emotion) for mystery and sad stories. Do not mix k and n in one video.
- Do not make a huss story every day; the trend can end. Our own rule and story every time.

Numbers, 31 Dec 19:30: huss monster 778 views and 48 likes in 2 hours (6.2% likes, twice the others) but the weakest start: 65% left at 1 s, 44% at 2 s (door story 76% and 57%) and 12% finished. So the meme earns likes, but a crowd chant as the very first sound loses people. Start with the rule sentence and a clear picture, chant second.

Style of the biggest "in this town" videos (research and measurements, 2026-12-31)
- Measured on a video with 2M likes: a cut every 1.45 s on average, the camera always moves slowly, picture much darker than ours (average brightness 55 of 255, ours 86-96) but stronger colours (saturation .76, ours .60). Dark blue or purple night, and only the important thing glows. One glow colour per meaning (blue = normal, red = danger), so the picture explains the rule without words.
- To do in our look: night scenes darker (calm(), DARK, lower hemi), one strong glowing thing per shot, wet street that mirrors the glow, floating light dust, thin fog, warm lamps against blue. Keep faces readable with a small key light.
- One slow camera move per shot (push in, slide or slow tilt); crash zoom only on a shock. Change between close face and wide town. One shot per sentence or shorter.
- Captions: one or two words at a time, bold, black outline, above the bottom fifth of the picture.
- Story: strange rule in the first sentence, three steps that get worse, twist. The biggest ones are creepy rules (a monster that copies your voice) or status rules (report card decides the size of your house).

Memes checked on 2026-12-31 (check again before using one, they go old fast)
- El Silbon, the whistler: old folk legend from Venezuela and Colombia, huge since a cartoon of 20 Dec 2026 (about 40M views in nine days). Rule everybody knows: loud whistle = far away, quiet whistle = right behind you. Fresh. Use only the idea of the reversed whistle in our own story with our own creature and our own whistle melody. Never copy the cartoon, its design, its sound, and leave out the violent parts of the legend.
- Huss huss huss: still big, at its top now.
- Jupiter 2011 and the "keys": top was around 24-29 Nov 2026, now old. DO NOT USE the keys: the word began as a sound-alike of an insult that tells people to hurt themselves. A fake plane or space crash recording does not fit us either.

Huss sound, final version (measured on a clip Dainius sent, 31 Dec; rebuilt from nothing in hussmake.py, no audio taken)
- One huss = a short squeaky puff, not a spoken word: 0.09 s of voice where the pitch jumps from 330 to 455 Hz and falls back to 300, then a sharp s (0.08 s, about 20 dB softer). Hard start, 10 ms.
- Three in 0.55 s (0, .213, .401 s), one set every .968 s, two sets in a row. About .3 s of silence after the sentence, about .35 s after the chant.
- About 6 dB louder than the narrator, more than an octave above him (voice about 154 Hz). The contrast between the flat voice and the loud squeaky huss IS the joke.
- Older huss sounds were heard as a rude word. After any change run the speech check on huss.wav and on a set of three.

New in places5.js (whistle story): whistler() tall furry creature (run, puff, mouth, sweat, band with sneakers), notes() glowing music notes, mood8() wet lamp shine, light dust and mist, bandOn() sweatbands, eyes2() giant red eyes. In shots.js: night(z,k) = dark blue night, runM() = Milo running and doing huss exactly on the sound (hk, hmo read the h lines). Sounds whis1 loud and far, whis2, whis3 quiet and close, step. A script line of voice h with an id that starts with m is the deep tired huss.
Mouths of creatures: dark and flat, never a pale or pink tube.
Captions now show one or two words; huss words are exactly on the sound.

Numbers, 1 Jan 2027 15:45 UTC (TikTok): huss monster 827 views, 10.4 s average, 11% finished, 49 likes. Door 783 views, 10.8 s, 15%. Whistle 592 views, 10.5 s, 12%, 37 likes. Melting town 704 views, 11.2 s, 10%. Ducks 475 views, 16.0 s, 16%.
- Left at 1 / 2 / 3 / 5 / 10 s: door 75 56 45 31 22 %, whistle 69 55 46 32 22 %, huss 64 43 38 28 21 %. Almost everybody who leaves does it before second 6; after second 10 the line is nearly flat. So seconds 0-6 decide, not the ending.
- New tests made on 1 Jan: (1) something impossible HAPPENS in the first second (reflection jumps out of the mirror; sleeping man is sucked into the clock at 0:00), (2) no "RULE #1" text or explanation, the second sentence already is a joke, (3) shorter: 35 and 39 s. Compare with the numbers above.

New on 1 Jan 2027
- places6.js: bath = bathroom with a REAL mirror: a second mirrored room behind the glass (z below 0). c.mir = mirrored Milo, flipX(person) after set() mirrors a person (the name MILO on the hoodie reads backwards), wrote(k) = HELP written on the foggy glass, starer() = creature with 24 eyes and eye drops, kitchen island isl with dishes or cakesP (pancakes), mBoard = blackboard with mirrored text. For a shot from inside the mirror the person in the real room needs ry:PI.
- places7.js: ban(year) banner, clockAt() town clock, fw() and show() fireworks, bench + sit(), sleepDog(), zzz(), boombox, sister in three ages (sis, sisM, sisO with glasses and shawl, always yellow dress and red star clip), future(t) town with flying cars.
- post.js: SAT = 0 makes the whole picture grey, KEEP=[[x,y,z,radius]] keeps a soft circle of colour around someone (max 2), GHOST.push(person.g) makes someone a pale ghost. Reset for every frame.
- New sounds: fw fw2 snore slurp rew cheer. Voice g = old woman (pink captions). The running headband is off now (bMilo.visible=true in a shot to use it).
- Two stories at once: copy /home/claude/g to /home/claude/g2 and replace the path in *.py and build.sh, then write the second story while the first one renders (about 9 minutes each).

Sound test, 1 Jan 2027 evening: folder sound2 holds a second version of theme.py, voice_eq.json, tts.py and audio.py (narrator higher and closer, short pauses, slow original piano and strings theme in stereo, louder). Used for the moon string video after Dainius asked for a voice and music nearer to the big channels. Not used: on 2 Jan 2027 he chose the faster clean voice instead. Do not copy these files over the normal ones.

PLAN FROM 2 JAN 2027: make people stay and answer (Dainius: "do something so people want to watch it more"). These rules win over older ones above when they differ.
Numbers (TikTok, 2 Jan): 8 videos, 475-887 views each, 99% from the For You page, 0 comments and 1 share in total. Left at 1/2/3/5/10 s: mirror 81 69 57 39 31, New Year 70 56 51 43 37, moon string 80 64 52 43 31, whistle 71 56 47 32 22. Full watched 21-24% for the three newest, 11-16% for the older ones. Average watched: New Year 14.8 s (best), moon 12.6, mirror 12.5. Instagram: 1.5-1.6k views on timer, mirror, New Year and moon, 240-300 on the rest. YouTube 1.0-1.6k.
What follows from that (ideas to test, not proven):
1. Milo's own problem comes FIRST, in the first 4 seconds. People leave while we tell jokes about the neighbours at 3-10 s. Order now: rule + what is happening to Milo right now, then at most 2 quick jokes, then danger, choice, twist.
2. First sentence at most 8 words. First frame = one big scared face plus the strange thing, already moving, readable as a still picture. Something happens again at 1.0, 2.0 and 3.0 s. No wide shot and no calm shot before second 5.
3. Length 21-28 s, about 75-95 words with the faster voice.
4. A strong feeling carries it: someone Milo loves is at risk (dog, sister, mom, best friend). The New Year story did that and held people longest.
5. Every video ends on a real choice with two sides, spoken by Milo and shown as two big words at the top (P(t,'OPEN IT?','#8fe08a',..,330) and P(t+.3,'OR RUN?','#ff5a5a',..,500)). Both answers must be defendable, so people disagree. It must fit the story; then the last picture loops into the first.
6. The caption asks the same choice in a few words ("Open it or leave it?"). No begging for likes, comments, shares or follows.
7. Put one small odd detail in the background that is never explained (something in a window, a wrong shadow), so people watch again. Note it in stories.md.
8. Change one big thing per video and write in stories.md what was tested. Next run: compare 3 s, 5 s, full watched and comments with the numbers above, keep what worked, drop what did not.
Report: give Dainius one ready question per video that he can post as his own comment and pin.

New on 2 Jan 2027 (evening)
- Numbers at 15:45 UTC (TikTok): New Year 888 views, 14.8 s average, 24% finished (best); mirror 899, 12.9 s, 22%; moon 878, 12.6 s, 23%; whistle 819, 10.8 s, 12%, 58 likes. Still 0 comments on every video. Left after 1 / 2 / 3 / 5 / 10 s: mirror 81 69 56 40 32, moon 80 64 52 43 31, New Year 70 56 51 43 37. These are the numbers to beat.
- Both videos of this day are the first ones made with the plan above: 27 s, problem in the second sentence, end on a choice. Compare 3 s, 5 s, finished and comments with the line above. The difference between the two: rain_sister has two voices and one human mystery; stop_time has one voice, a dog and a creature.
- places9.js: rain(z) with ground rings, fall() = socks and lost things falling, umbAt(person) umbrella, puddle(), splash(), drips(), wig; place 'home' = house front with a window and a real room behind it (people wet, dry, milo; homeL() light, run9(k) writes RUN on the glass, spoon9); SNW snow town, flakes(t) snow (fixed t = frozen in the air), froz() in old/stop_time = frozen world look, prt() and trail9() footprints, puff9(), piaAt() grand piano, clapW() shock wave, shape(k,x,z,ry,s,eye) = something invisible seen only through snowflakes.
- People behind the window are dark unless winL is moved in front of them (see old/rain_sister).
- New voice s = little sister (pink captions). New sounds: crunch splash rainbed freeze clap write.
- test.sh 0 1.4 20.8 = quick sheet of only these seconds.
- Two stories at once in g and g2: cp -r g g2 (rsync is not installed), then replace the path in *.py and build.sh. One render takes about 9 minutes.
- Mix: effects go down 72% while somebody talks, no saturation, one fixed gain plus a limiter in build.sh (no loudnorm). Keep low drones and thunder off the words. Run the speech check on the finished mp4, not only on voice.wav: every word must be understood. Avoid short unclear words ("it's socks" was heard as "sucks").
- shots.js may set const TS: it speeds up the time l inside each shot (old/rain_sister and old/stop_time use it because they were timed for the slower voice). New stories do not need it.
