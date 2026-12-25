"""Writes assets/college.txt: the 32 college teams, one line each, in the form of teams.txt and kits.txt together.
Run from the top of the repository."""
# key|school|name|group|helmet|stripe|mask|jersey|number|edge|sleeve|second|pants|pants stripe|socks|second color for the road pants|alternate|its number|cuts sleeve,pants|logo on dark, helmet, grass: n or d|flip|stadium|board|surface|seats|rating
T='''UGA|Georgia|Bulldogs|0 East|BA0C2F|-|1A1A1A|BA0C2F|FFFFFF|000000|000000|FFFFFF|C9C9C9|BA0C2F|BA0C2F|000000|FFFFFF|5,3|nnn|n|Sanford Stadium|corner|grass|C8102E|90
FLA|Florida|Gators|0 East|FA4616|-|FFFFFF|0021A5|FFFFFF|FA4616|FA4616|FFFFFF|FFFFFF|FA4616|0021A5|FA4616|FFFFFF|2,1|ddd|y|The Swamp|ends|grass|0021A5|82
TENN|Tennessee|Volunteers|0 East|FFFFFF|FF8200|FFFFFF|FF8200|FFFFFF|58595B|FFFFFF|58595B|FFFFFF|FF8200|FF8200|4B4B4D|FF8200|3,3|nnn|n|Neyland Stadium|corner|grass|FF8200|86
SC|South Carolina|Gamecocks|0 East|FFFFFF|73000A|000000|73000A|FFFFFF|000000|000000|FFFFFF|FFFFFF|73000A|000000|000000|FFFFFF|1,1|dnd|n|Williams-Brice Stadium|ends|grass|73000A|80
TEX|Texas|Longhorns|0 North|FFFFFF|-|FFFFFF|BF5700|FFFFFF|BF5700|BF5700|FFFFFF|FFFFFF|BF5700|FFFFFF|333F48|FFFFFF|5,5|dnd|y|Texas Memorial Stadium|ends|turf|BF5700|90
OU|Oklahoma|Sooners|0 North|841617|FFFFFF|FFFFFF|841617|FFFFFF|841617|FFFFFF|841617|FDF9D8|841617|841617|3A3A3C|FFFFFF|0,1|ddd|n|Oklahoma Memorial Stadium|ends|grass|841617|86
TAMU|Texas A&M|Aggies|0 North|500000|FFFFFF|FFFFFF|500000|FFFFFF|500000|FFFFFF|500000|FFFFFF|500000|500000|111111|FFFFFF|2,3|ddd|n|Kyle Field|ends|grass|500000|87
ARK|Arkansas|Razorbacks|0 North|FFFFFF|9D2235|FFFFFF|9D2235|FFFFFF|000000|FFFFFF|000000|FFFFFF|9D2235|9D2235|2E2E30|FFFFFF|1,1|dnd|y|Razorback Stadium|corner|grass|9D2235|76
ALA|Alabama|Crimson Tide|0 South|9E1B32|FFFFFF|828A8F|9E1B32|FFFFFF|9E1B32|9E1B32|FFFFFF|FFFFFF|9E1B32|FFFFFF|2B2B2E|FFFFFF|5,0|ddd|n|Bryant-Denny Stadium|corner|grass|9E1B32|89
AUB|Auburn|Tigers|0 South|FFFFFF|E87722|0C2340|0C2340|FFFFFF|E87722|E87722|FFFFFF|FFFFFF|E87722|0C2340|E87722|FFFFFF|2,1|dnd|n|Jordan-Hare Stadium|ends|grass|0C2340|80
LSU|LSU|Tigers|0 South|FDD023|461D7C|461D7C|461D7C|FFFFFF|FDD023|FDD023|FFFFFF|FDD023|461D7C|461D7C|FDD023|461D7C|2,1|dnd|n|Tiger Stadium|corner|grass|461D7C|85
MISS|Ole Miss|Rebels|0 South|14213D|CE1126|FFFFFF|14213D|FFFFFF|CE1126|CE1126|FFFFFF|A7A9AC|CE1126|14213D|CE1126|FFFFFF|2,1|ddd|n|Vaught-Hemingway Stadium|ends|turf|CE1126|86
CLEM|Clemson|Tigers|0 West|F56600|FFFFFF|522D80|F56600|FFFFFF|522D80|522D80|FFFFFF|FFFFFF|F56600|F56600|522D80|FFFFFF|0,1|ddn|n|Memorial Stadium|ends|grass|F56600|84
FSU|Florida State|Seminoles|0 West|CEB888|782F40|782F40|782F40|FFFFFF|CEB888|CEB888|000000|CEB888|782F40|782F40|17171A|CEB888|3,1|nnn|y|Doak Campbell Stadium|corner|grass|782F40|79
MIA|Miami|Hurricanes|0 West|FFFFFF|F47321|005030|F47321|FFFFFF|005030|005030|FFFFFF|FFFFFF|005030|F47321|005030|FFFFFF|0,1|nnn|n|Hard Rock Stadium|corner|grass|F47321|87
ND|Notre Dame|Fighting Irish|0 West|C99700|-|8A8D8F|0C2340|FFFFFF|C99700|0C2340|C99700|C99700|0C2340|0C2340|00843D|C99700|5,5|nnd|n|Notre Dame Stadium|ends|turf|0C2340|89
OSU|Ohio State|Buckeyes|1 East|A7B1B7|BB0000|8A8D8F|BB0000|FFFFFF|000000|FFFFFF|000000|A7B1B7|BB0000|BB0000|17171A|BB0000|1,1|dnd|n|Ohio Stadium|corner|turf|BB0000|92
MICH|Michigan|Wolverines|1 East|00274C|FFCB05|00274C|00274C|FFCB05|00274C|00274C|FFCB05|FFCB05|00274C|00274C|FFCB05|00274C|5,5|nnn|n|Michigan Stadium|ends|turf|00274C|87
PSU|Penn State|Nittany Lions|1 East|FFFFFF|041E42|FFFFFF|041E42|FFFFFF|041E42|041E42|FFFFFF|FFFFFF|041E42|FFFFFF|6D7F99|FFFFFF|5,5|dnd|y|Beaver Stadium|corner|grass|1E4F91|86
MSU|Michigan State|Spartans|1 East|18453B|FFFFFF|FFFFFF|18453B|FFFFFF|18453B|FFFFFF|18453B|FFFFFF|18453B|18453B|17171A|FFFFFF|0,1|ddd|y|Spartan Stadium|ends|grass|18453B|76
ORE|Oregon|Ducks|1 West|154733|-|FEE123|154733|FEE123|FEE123|FEE123|154733|FEE123|154733|154733|FEE123|154733|4,4|ddd|n|Autzen Stadium|ends|turf|FEE123|90
USC|USC|Trojans|1 West|990000|FFC72C|FFC72C|990000|FFC72C|990000|FFC72C|990000|FFC72C|990000|990000|17171A|FFC72C|0,1|nnn|n|Los Angeles Coliseum|corner|grass|990000|86
WIS|Wisconsin|Badgers|1 West|FFFFFF|C5050C|FFFFFF|C5050C|FFFFFF|C5050C|FFFFFF|C5050C|FFFFFF|C5050C|C5050C|1E1E20|FFFFFF|0,0|nnn|n|Camp Randall Stadium|ends|turf|C5050C|78
NEB|Nebraska|Cornhuskers|1 West|FFFFFF|E41C38|E41C38|E41C38|FFFFFF|E41C38|FFFFFF|E41C38|FFFFFF|E41C38|E41C38|1C1C1E|E41C38|0,3|nnn|n|Nebraska Memorial Stadium|corner|turf|E41C38|80
COLO|Colorado|Buffaloes|1 North|0B0B0C|CFB87C|CFB87C|0B0B0C|CFB87C|0B0B0C|CFB87C|A2A4A3|CFB87C|0B0B0C|0B0B0C|CFB87C|0B0B0C|3,4|nnn|y|Folsom Field|ends|grass|CFB87C|77
UTAH|Utah|Utes|1 North|FFFFFF|CC0000|CC0000|CC0000|FFFFFF|000000|FFFFFF|000000|FFFFFF|CC0000|CC0000|1A1A1C|CC0000|2,1|dnd|n|Rice-Eccles Stadium|corner|turf|CC0000|82
KSU|Kansas State|Wildcats|1 North|C4C6C8|512888|C4C6C8|512888|FFFFFF|C4C6C8|C4C6C8|FFFFFF|C4C6C8|512888|512888|1D1D20|C4C6C8|0,1|dnd|y|Bill Snyder Family Stadium|ends|turf|512888|80
ISU|Iowa State|Cyclones|1 North|C8102E|F1BE48|C8102E|C8102E|FFFFFF|F1BE48|F1BE48|FFFFFF|F1BE48|C8102E|C8102E|F1BE48|C8102E|1,1|nnn|n|Jack Trice Stadium|ends|grass|C8102E|80
TTU|Texas Tech|Red Raiders|1 South|101011|CC0000|CC0000|101011|FFFFFF|CC0000|CC0000|FFFFFF|101011|CC0000|101011|CC0000|FFFFFF|4,4|ddd|n|Jones AT&T Stadium|corner|turf|CC0000|86
OKST|Oklahoma State|Cowboys|1 South|FFFFFF|FF7300|000000|FF7300|FFFFFF|000000|000000|FFFFFF|FFFFFF|000000|FF7300|1A1A1B|FF7300|3,3|dnd|n|Boone Pickens Stadium|ends|turf|FF7300|74
TCU|TCU|Horned Frogs|1 South|4D1979|A3A9AC|A3A9AC|4D1979|FFFFFF|A3A9AC|A3A9AC|FFFFFF|FFFFFF|4D1979|4D1979|17171A|FFFFFF|4,4|ddd|n|Amon G. Carter Stadium|corner|grass|4D1979|80
BYU|BYU|Cougars|1 South|FFFFFF|0047BA|FFFFFF|0047BA|FFFFFF|0047BA|FFFFFF|0047BA|FFFFFF|0047BA|0047BA|0A1F44|FFFFFF|0,1|nnd|n|LaVell Edwards Stadium|ends|grass|0047BA|82'''
def rgb(h): return [int(h[i:i+2],16)/255 for i in (0,2,4)]
def far(a,b): return sum(abs(x-y) for x,y in zip(rgb(a),rgb(b)))
W='F4F5F6'; K='141416'
def pick(back,l,d=0.8): return next(c for c in l+['FFFFFF','101012'] if far(c,back)>d)
o=['# What the 28 fields of a pro line are up to the rating (see teams.txt), then: cuts, which drawing of the logo goes on dark, helmets and grass, and the alternate, rivalry and color rush of kits.txt. Written by tools/college.py.']
for n,l in enumerate(T.split('\n')):
    k,city,name,g,sh,st,mk,j,nu,e,s1,s2,pa,ps,so,al,an,cut,art,fl,place,board,surf,seats,rate=l.split('|')
    conf,div=g.split(' '); conf=['American','National'][int(conf)]
    main=j if far(j,W)>0.9 else al
    away=[main,pick(main,[e,s1,s2]),main,pick(main,[s1,s2,e]),pa if far(pa,W)>0.35 else W,pick(pa,[main,ps]),main]
    # Alternate: the other color head to toe. Rivalry: dark, with a pattern in the cloth. Color rush: his main color everywhere.
    an=an if far(an,al)>0.5 else pick(al,[j,'FFFFFF'])
    alt=[al,an,pick(al,[j,e]),an,al,an,al,al if far(al,'FFFFFF')<2.6 else sh,'-',an,str((n+2)%5),str(n%5),'0']
    dark=K if far(j,K)>0.6 and far(al,K)>0.5 else (al if far(al,j)>0.7 and far(al,W)>0.7 else '3C3F46')
    hi=pick(dark,[j,s1,s2,e,al],0.9); riv=[dark,hi,pick(dark,[W]),hi,dark,hi,dark,dark,hi,hi,['0','2','3','4'][n%4],str((n+1)%5),str([1,5,4,6,8,3,2,7][n%8])]
    r1=pick(j,[nu,s1,s2]); rush=[j,r1,pick(j,[e,s2]),j,r1,'0']
    o.append('|'.join([k,city,name,conf+' '+div,sh,st,mk,j,nu,e,s1,s2,pa,ps,so]+away+[fl,place,'open',board,surf,'2',seats,rate,cut,art,' '.join(alt),' '.join(riv),' '.join(rush)]))
open('assets/college.txt','w').write('\n'.join(o)+'\n')
