#!/bin/bash
cd /tmp/tut
rec(){ VD=/tmp/tut/v30/$1 FROM=$2 TO=$3 SPD=1 timeout 7000 python3 -u rec2.py > v30/r$1.log 2>&1; echo DONE >> v30/r$1.log; }
( rec AE 0 5; rec I 8 9; rec K 10 11; rec M 12 13; rec O 14 15 ) &
( rec FGH 5 8; rec J 9 10; rec L 11 12; rec N 13 14; rec P 15 16 ) &
wait
