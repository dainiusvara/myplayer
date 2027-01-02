#!/bin/bash
# build.sh check  -> test frames sh0.jpg, sh1.jpg ... ; build.sh render NAME -> NAME.mp4
cd /home/claude/g
( echo "import PHOTO from './photo.jpg';"; cat top.js world.js places2.js places3.js places4.js places5.js places6.js places7.js places8.js places9.js post.js kit.js shots.js engine.js ) > main.js && npx esbuild main.js --bundle --outfile=b.js --loader:.json=json --loader:.jpg=dataurl --log-level=error || exit 1
if [ "$1" = check ]; then rm -f sh?.jpg; python3 sheet.py sh | grep -v -e "GL Driver" -e toNonIndexed; ls sh?.jpg; exit; fi
python3 audio.py || exit 1; rm -f p0.mp4 p1.mp4
python3 ren.py 0 2 > r0.log 2>&1 & python3 ren.py 1 2 > r1.log 2>&1 & wait
[ -f p0.mp4 ] && [ -f p1.mp4 ] || { cat r0.log r1.log; exit 1; }
printf "file p0.mp4\nfile p1.mp4\n" > l.txt
G=$(ffmpeg -hide_banner -i mix.wav -af ebur128 -f null - 2>&1 | grep "I:" | tail -1 | awk '{print -14-$2}')
ffmpeg -y -loglevel error -f concat -i l.txt -i mix.wav -map 0:v -map 1:a -c:v copy -af "volume=${G}dB,alimiter=limit=0.70:attack=4:release=80:level=false" -ar 48000 -c:a aac -b:a 192k -movflags +faststart "$2.mp4"
ffmpeg -y -loglevel error -i "$2.mp4" -vf "fps=1/2.6,scale=216:-1,tile=8x3" -frames:v 1 chk.jpg
ffprobe -v error -show_entries stream=codec_name,width,height,duration -of compact "$2.mp4"; echo RENDERED
