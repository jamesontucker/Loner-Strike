#!/bin/bash
# test_stable.sh: gm_botvoice keeps every bot's voice: (1) a small pack, (2) the pack grows (no stored bot may
# change voice), (3) a stored voice is dropped with a retired.ini replacement (exactly those bots move, once)
export LC_ALL=C; B=~/bv; D=$B/srv/cstrike/addons/amxmodx/data/gm_botvoice; export PW
mk() { # voices.ini with n men and women per band (fake names; assignment needs no clips)
  : > $D/voices.ini; i=1
  for a in 19 23 30 45; do for k in $(seq 1 $1); do echo "m${a}_$k m $a English $i" >> $D/voices.ini; i=$((i+1)); echo "f${a}_$k f $a English $i" >> $D/voices.ini; i=$((i+1)); done; done
  for l in German Russian Portuguese French Spanish Italian; do for k in $(seq 1 $1); do echo "${l:0:2}m$k m 26 $l $i" >> $D/voices.ini; i=$((i+1)); done; done
}
run() { $B/sim.sh start de_dust2; sleep 30; PW=$(cat $B/rp); python3 ~/sim/rcon.py 27450 gm_botvoice_who > $B/who_$1.txt; Q=0 $B/sim.sh stop; }
snap() { awk -F'\t' '{v[$2]=$1} END{for(n in v) print n"\t"v[n]}' $D/assigned.ini | sort; }
cp $D/voices.ini $B/voices.keep; rm -f $D/assigned.ini $D/retired.ini
mk 1; run 1; snap > $B/s1.txt
mk 4; run 2; snap > $B/s2.txt
fail=0
join -t $'\t' $B/s1.txt $B/s2.txt | awk -F'\t' '$2!=$3{print "CHANGED " $0; f=1} END{exit f}' || fail=1
echo "step 2: $(wc -l < $B/s1.txt) bots stored after a 14-voice pack, $(wc -l < $B/s2.txt) after it grew to 56; changed: $fail"
# drop one stored voice, retire it to a replacement
v=$(sed -n 's/^\[botvoice\] .*: \([^ ]*\) (man.*/\1/p' $B/who_2.txt | head -1); r=$(awk -v v=$v '$1!=v && $2=="m"{print $1; exit}' $D/voices.ini)
grep -v "^$v " $D/voices.ini > $D/v.tmp && mv $D/v.tmp $D/voices.ini; echo "$v $r" > $D/retired.ini
run 3; snap > $B/s3.txt
# bots in game 3: one that had the dropped voice now has the replacement; everyone else kept theirs
sed -n 's/^\[botvoice\] \(.*\): \([^ ]*\) (.*/\1\t\2/p' $B/who_3.txt | sort > $B/w3.txt
join -t $'\t' $B/s2.txt $B/w3.txt | awk -F'\t' -v v=$v -v r=$r '($2==v && $3!=r) || ($2!=v && $2!=$3){print "WRONG " $0; f=1} END{exit f}' || fail=1
moved=$(join -t $'\t' $B/s2.txt $B/w3.txt | awk -F'\t' -v v=$v '$2==v' | wc -l)
echo "step 3: dropped $v (retired to $r): $moved bot(s) in game moved to $r and stored: $(grep -c "^$r	" $D/assigned.ini) line(s); others unchanged: $([ $fail = 0 ] && echo yes || echo NO)"
cp $B/voices.keep $D/voices.ini; rm -f $D/retired.ini $D/assigned.ini
[ $fail = 0 ] && echo PASS || echo FAIL
