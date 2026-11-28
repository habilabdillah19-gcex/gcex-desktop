#!/bin/bash
cd /tmp/tut/v28
cv(){ f=$(ls $1/*.webm | head -1); ffmpeg -y -loglevel error -i $f -vf "setpts=PTS/1.25,fps=25" -c:v libx264 -preset veryfast -crf 27 -pix_fmt yuv420p -an seg_$1.mp4; }
for d in AE I K L M N O P; do cv $d; done
printf "file 'seg_%s.mp4'\n" AE I K L M N O P > cat.txt
ffmpeg -y -loglevel error -f concat -safe 0 -i cat.txt -c copy /mnt/user-data/outputs/Demo_Pit_Studio_Lengkap_28Nov.mp4
echo VDONE > vdone.log
