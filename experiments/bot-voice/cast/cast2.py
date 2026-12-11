# The cast. Each voice: id, sex, years, language of its reference, plain description, reference mood.
# Bots map to voices by age, region and (rare) sex; see voicemap.py. Invented voices only.
N=" Normal volume, close to a headset microphone, talking to friends."
EN={'calm':"yeah, I don't know. I think they're, uh, they're probably just gonna go long again. we can wait a bit and see, I guess.",
'a':"no, dude, I had him. I had him the whole time, and then it just, like, didn't count. I don't even know, man.",
'b':"wait, what? no. no, he was, like, all the way over there. how did he even see me.",
'c':"yeah, I'm, like, so tired. I should've gone to bed an hour ago. one more, and then I'm actually done.",
'd':"okay, no, that was, that was so stupid. why did I do that. I don't know why I did that.",
'e':"hang on, hang on, my phone's, uh. okay, sorry, I'm back. what'd I miss?"}
NAT={'German':{'calm':"ja, keine Ahnung. ich glaub, die gehen wieder lang. wir können ja mal kurz warten, oder?",'a':"nee, Alter, ich hatte den doch. ich hab den die ganze Zeit getroffen, und dann, keine Ahnung. egal."},
'Russian':{'calm':"да не знаю. по-моему, они опять на длину пойдут. давай подождём немного, посмотрим.",'a':"не, ну я же в него попал. я его всё время бил, а он, блин, не умер. ну и ладно."},
'Portuguese':{'calm':"ah, sei lá. acho que eles vão pro longo de novo. dá pra esperar um pouco, né?",'a':"não, mano, eu tinha ele. tava acertando o tempo todo, e aí, sei lá, não morreu. enfim."},
'French':{'calm':"ouais, je sais pas. je pense qu'ils vont encore aller en long. on peut attendre un peu, non?",'a':"non mais je l'avais, là. je le touchais tout le temps, et puis, je sais pas, il est pas mort. bref."},
'Spanish':{'calm':"sí, no sé. creo que van a ir por largo otra vez. podemos esperar un poco, ¿no?",'a':"no, tío, lo tenía. le estaba dando todo el rato y, no sé, no se murió. bueno, da igual."},
'Italian':{'calm':"sì, boh. secondo me vanno di nuovo lungo. possiamo aspettare un attimo, no?",'a':"no, dai, ce l'avevo. lo stavo colpendo tutto il tempo e, boh, non è morto. vabbè."}}
ann=" A little annoyed, still talking normally."; am=" Quietly amused, still talking normally."; ti=" A little tired."
def V(i,sex,yrs,lang,desc,mood): return dict(id=i,sex=sex,age=yrs,lang=lang,desc=desc,mood=mood)
NEW=[
V('17','m',18,'English',"Male, about 18 years old. Medium pitch, a little breathy. Quick pace.",'calm'),
V('18','m',19,'English',"Male, about 19 years old. Medium-low pitch, a bit flat. Medium pace."+ann,'a'),
V('19','m',20,'English',"Male, about 20 years old. Low pitch, mumbles a little. Slow pace."+ti,'c'),
V('20','m',21,'English',"Male, about 21 years old. Medium pitch, slightly hoarse. Medium pace.",'e'),
V('21','m',19,'English',"Male, about 19 years old. Medium pitch, slightly nasal. Medium pace.",'b'),
V('22','m',23,'English',"Male, about 23 years old. Low pitch, calm and flat. Medium pace.",'calm'),
V('23','m',30,'English',"Male, about 30 years old. Low pitch, warm. Medium pace."+am,'d'),
V('24','m',35,'English',"Male, about 35 years old. Medium pitch, flat. Medium pace.",'calm'),
V('25','m',28,'English',"Male, about 28 years old. Medium-low pitch, quiet. Slow to medium pace."+ti,'c'),
V('26','m',42,'English',"Male, about 42 years old. Low pitch, gravelly. Medium pace."+ann,'a'),
V('27','m',48,'English',"Male, about 48 years old. Medium-low pitch, dry. Medium pace.",'calm'),
V('28','m',52,'English',"Male, about 52 years old. Low pitch, hoarse. Slow pace."+ti,'c'),
V('29','m',57,'English',"Male, about 57 years old. Low pitch, rough. Medium pace."+ann,'a'),
V('30','f',19,'English',"Female, about 19 years old. Medium-low pitch, slightly breathy. Medium pace.",'b'),
V('31','f',44,'English',"Female, about 44 years old. Low pitch, calm. Medium pace.",'calm'),
V('32','m',19,'German',"Male, about 19 years old, German. Medium pitch. Medium pace.",'calm'),
V('33','m',25,'German',"Male, about 25 years old, German. Medium-low pitch. Medium pace."+ann,'a'),
V('34','m',33,'German',"Male, about 33 years old, German. Low pitch, a bit hoarse. Medium pace.",'calm'),
V('35','m',46,'German',"Male, about 46 years old, German. Low pitch. Slow to medium pace."+ann,'a'),
V('36','m',21,'Russian',"Male, about 21 years old, Russian. Medium-low pitch. Medium pace."+ann,'a'),
V('37','m',28,'Russian',"Male, about 28 years old, Russian. Low pitch, flat. Medium pace.",'calm'),
V('38','m',39,'Russian',"Male, about 39 years old, Russian. Low pitch, rough. Slow pace.",'calm'),
V('39','m',19,'Portuguese',"Male, about 19 years old, Brazilian. Medium pitch. Quick pace."+ann,'a'),
V('40','m',26,'Portuguese',"Male, about 26 years old, Brazilian. Medium-low pitch. Medium pace.",'calm'),
V('41','m',34,'Portuguese',"Male, about 34 years old, Brazilian. Low pitch, a bit raspy. Medium pace.",'calm'),
V('42','m',23,'French',"Male, about 23 years old, French. Medium pitch. Medium pace.",'calm'),
V('43','m',36,'French',"Male, about 36 years old, French. Low pitch. Medium pace."+ann,'a'),
V('44','m',22,'Spanish',"Male, about 22 years old, from Spain. Medium pitch. Quick pace.",'calm'),
V('45','m',31,'Spanish',"Male, about 31 years old, from Spain. Medium-low pitch. Medium pace."+ann,'a'),
V('46','m',27,'Italian',"Male, about 27 years old, Italian. Medium-low pitch. Medium pace.",'calm'),
V('47','f',26,'German',"Female, about 26 years old, German. Medium-low pitch. Medium pace.",'calm'),
V('48','f',24,'Portuguese',"Female, about 24 years old, Brazilian. Medium-low pitch. Medium pace.",'calm'),
]
def ref_text(v): return (NAT[v['lang']][v['mood']] if v['lang']!='English' else EN[v['mood']])
