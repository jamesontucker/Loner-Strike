# Lines made ahead in every voice (best take kept), and how they're matched.
# (id, text spoken, check words with Whisper)
OUT=[('fuck','fuck!',1),('fuck2','ah, fuck.',1),('noway','no way.',1),('nice','nice.',1),('niceone','nice one.',1),
('nt','N T.',0),('nicetry','nice try.',1),('omg','oh my god.',1),('dude','dude.',1),('bro','bro.',1),('what','what?',1),
('ugh','ugh.',0),('comeon','oh, come on.',1),('serious','are you serious?',1),('laugh','ha ha ha.',0),('laugh2','ha, okay.',0),
('sigh','haah. okay.',0),('lol','lol.',0),('howwhat','what? how?',1),('close','so close.',1)]
CALL=[('omw','on my way.',1),('gotit','got it.',1),('okay','okay.',1),('yeah','yeah.',1),('copy','copy.',1),
('holdb','holding B.',1),('holda','holding A.',1),('gob','going B.',1),('goa','going A.',1),('rotate','rotating.',1),
('oneb','one B.',1),('twoa','two A.',1),('oneleft','one left.',1),('hesone',"he's one.",1),('heslow',"he's low.",1),
('imlow',"I'm low.",1),('bombdown',"bomb's down.",1),('planting','planting.',1),('defusing','defusing.',1),('coverme','cover me.',1),
('wait','wait.',1),('watchout','watch out.',1),('sorry','sorry.',1),('mybad','my bad.',1),('thanks','thanks.',1),('gg','G G.',0),('backup','need backup.',1)]
NATIVE={'German':[('n_fuck','scheiße!'),('n_dude','alter.'),('n_no','nein!')],
'Russian':[('n_fuck','блин!'),('n_dude','да ладно.'),('n_no','ну всё.')],
'Portuguese':[('n_fuck','caralho!'),('n_dude','nossa.'),('n_no','boa!')],
'French':[('n_fuck','putain!'),('n_dude','non mais.'),('n_no','bien joué.')],
'Spanish':[('n_fuck','¡joder!'),('n_dude','venga.'),('n_no','qué va.')],
'Italian':[('n_fuck','cazzo!'),('n_dude','dai.'),('n_no','bravo.')]}
ALL=OUT+CALL
