"""Our own 32 teams: names, stadiums, and players whose names are a twist on the ones in the file. Run once on the old files."""
import re,sys
T=dict(l.split('=') for l in '''ARI=Scorpions,Scorpion Dome
ATL=Dragons,Dragon Dome
BAL=Night Owls,Harbor Field
BUF=Mammoths,Ice Age Stadium
CAR=Riptide,Riptide Stadium
CHI=Gorillas,Lakefront Field
CIN=Sabercats,Riverfront Den
CLE=Boars,Lake Erie Field
DAL=Stampede,Stampede Dome
DEN=Stags,Summit Field
DET=Direwolves,Motor Dome
GB=Axemen,Timber Field
HOU=Rattlers,Rattler Dome
IND=Knights,Crossroads Dome
JAX=Crocs,Swamp Stadium
KC=Twisters,Twister Stadium
LA=Stallions,Sunset Stadium
LAC=Condors,Sunset Stadium
LV=Vultures,Neon Stadium
MIA=Makos,Biscayne Stadium
MIN=Polar Bears,Northern Dome
NE=Foxes,Colonial Field
NO=Bats,Crescent Dome
NYG=Rhinos,Empire Stadium
NYJ=Meteors,Empire Stadium
PHI=Griffins,Liberty Bell Field
PIT=Anvils,Three Rivers Yard
SEA=Tritons,Sound Stadium
SF=Samurai,Golden Bay Field
TB=Stingers,Bayside Stadium
TEN=Badgers,Music City Field
WAS=Minotaurs,Potomac Field'''.split('\n'))
AB={'NYG':'NYR','NYJ':'NYM','LAC':'LAX'}
o=[]
for l in open('assets/teams.txt'):
    if l[0]!='#':
        f=l.rstrip('\n').split('|'); n,p=T[f[0]].split(','); f[0]=AB.get(f[0],f[0]); f[2]=n; f[3]=f[3].replace('NFC','National').replace('AFC','American'); f[23]=p; l='|'.join(f)+'\n'
    o.append(l)
open('assets/teams.txt','w').writelines(o)
rows=[l.rstrip('\n').split('|') for l in open('assets/rosters.txt') if l[0]!='#']
real={(r[4]+' '+r[5]).lower() for r in rows}; lasts={r[5].lower() for r in rows}
V='aeiou'; bad=re.compile(r'(fuck|shit|cunt|cock|dick|dyke|nig|fag|gook|spic|kike|coon|rape|rapi|slut|whore|penis|nazi|hitl|tit|twat|tard|puss|piss|cum|homo|jap|chink|wop|turd|sex|porn|anus|anal|poop|fart|jew|damn|hell$|bitch|butt|boob|arse|^ass|asses)',re.I)
def spots(w):
    'Single vowels with a consonant on each side: the ones that can change without breaking the word.'
    return [i for i in range(1,len(w)-1) if w[i].lower() in V and w[i-1].lower() not in V+'y' and w[i+1].lower() not in V+'yw' and not (i==len(w)-2 and False)]
def swap(w,i,v): return w[:i]+(v.upper() if w[i].isupper() else v)+w[i+1:]
E={'a':'oei','e':'oai','i':'eao','o':'eai','u':'oai'}
C=[('ff','v'),('ll','ss'),('ee','oo'),('ea','oa'),('oo','ee'),('ai','ay'),('ie','ei'),('ow','ew'),('aw','ow'),('ou','au'),('ey','ay'),('y','i')]
A=dict(zip('ABCDEFGHIJKLMNOPQRSTUVWXYZ','EMKTAVJKEMCRNMAFKLZDOWVZIS'))
def twist(w,late,no):
    if w=='Shy': return 'Shay'
    m=re.search(r'( (Jr\.|Sr\.|II|III|IV|V))$',w); end=m.group(1) if m else ''; w=w[:len(w)-len(end)]
    s=spots(w); s=s[::-1] if late else s; out=[swap(w,i,v) for i in s for v in E[w[i].lower()]]
    for a,b in C:
        k=w.lower().find(a,1)
        if k>0: out.append(w[:k]+b+w[k+len(a):])
    out.append(A.get(w[0].upper(),'M')+w[1:]); out.append(w+'er')
    for x in out:
        if x.lower()!=w.lower() and not bad.search(x) and x.lower() not in no: return x+end
    raise SystemExit(w)
firsts={r[4].lower() for r in rows}; F={}; L={}; n=0
for r in rows:
    r[0]=AB.get(r[0],r[0]); a,b=r[4],r[5]
    F.setdefault(a,twist(a,True,set())); L.setdefault(b,twist(b,False,lasts)); r[4],r[5]=F[a],L[b]
    if bad.search(r[4]+r[5]) or (r[4]+' '+r[5]).lower() in real: print('LOOK',a,b,r[4],r[5])
open('assets/rosters.txt','w').write('# team|position|depth|number|first|last|inches|pounds|years|draft pick|skin|overall|SPD ACC AGI COD STR JMP STA INJ AWR THP SAC MAC DAC TUP CAR BTK TRK JKM SPM SFA CTH SPC RTE RLS TAK POW PUR BSH MCV ZCV PBK RBK KPW KAC (names twisted by tools/teams.py)\n'+''.join('|'.join(r)+'\n' for r in rows))
