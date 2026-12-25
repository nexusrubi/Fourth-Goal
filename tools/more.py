"""Writes assets/more.txt and assets/more/: more colleges and the high schools, for exhibitions, each line in the form of college.txt.
Run from the top of the repository, with a folder of the colleges' pictures (KEY-n.png and KEY-d.png), and one of the high schools' (img_NAME.gif)."""
import sys
from PIL import Image,ImageChops
# key|school|name|helmet|jersey|second color|third|stadium|rating
C='''UNC|North Carolina|Tar Heels|7BAFD4|7BAFD4|FFFFFF|13294B|Kenan Stadium|76
NCST|NC State|Wolfpack|FFFFFF|CC0000|FFFFFF|000000|Carter-Finley Stadium|77
VT|Virginia Tech|Hokies|630031|630031|CF4420|FFFFFF|Lane Stadium|77
UVA|Virginia|Cavaliers|232D4B|232D4B|F84C1E|FFFFFF|Scott Stadium|79
LOU|Louisville|Cardinals|FFFFFF|AD0000|000000|FFFFFF|Cardinal Stadium|81
PITT|Pittsburgh|Panthers|FFB81C|003594|FFB81C|FFFFFF|Steel City Stadium|79
GT|Georgia Tech|Yellow Jackets|B3A369|FFFFFF|B3A369|003057|Bobby Dodd Stadium|80
DUKE|Duke|Blue Devils|00539B|00539B|FFFFFF|000000|Wallace Wade Stadium|77
SYR|Syracuse|Orange|F76900|F76900|FFFFFF|000E54|The Dome|75
BC|Boston College|Eagles|BC9B6A|8C2633|BC9B6A|FFFFFF|Alumni Stadium|71
WAKE|Wake Forest|Demon Deacons|9E7E38|101010|9E7E38|FFFFFF|Winston-Salem Stadium|76
STAN|Stanford|Cardinal|FFFFFF|8C1515|FFFFFF|101010|Stanford Stadium|71
CAL|California|Golden Bears|003262|003262|FDB515|FFFFFF|Memorial Stadium|76
SMU|SMU|Mustangs|FFFFFF|CC0035|0033A0|FFFFFF|Gerald Ford Stadium|83
UK|Kentucky|Wildcats|0033A0|0033A0|FFFFFF|101010|Lexington Stadium|76
VAN|Vanderbilt|Commodores|101010|101010|CFAE70|FFFFFF|Nashville Stadium|83
MIZ|Missouri|Tigers|101010|101010|F1B82D|FFFFFF|Faurot Field|82
IOWA|Iowa|Hawkeyes|101010|101010|FFCD00|FFFFFF|Kinnick Stadium|82
IU|Indiana|Hoosiers|990000|990000|FFFFFF|EEEDEB|Bloomington Stadium|91
PUR|Purdue|Boilermakers|CEB888|101010|CEB888|FFFFFF|Ross-Ade Stadium|70
MINN|Minnesota|Golden Gophers|7A0019|7A0019|FFCC33|FFFFFF|Gopher Stadium|77
ILL|Illinois|Fighting Illini|E84A27|13294B|E84A27|FFFFFF|Champaign Stadium|82
MD|Maryland|Terrapins|FFFFFF|E03A3E|FFD520|101010|College Park Stadium|75
RUTG|Rutgers|Scarlet Knights|CC0033|CC0033|FFFFFF|5F6A72|Piscataway Stadium|74
NU|Northwestern|Wildcats|4E2A84|4E2A84|FFFFFF|101010|Lakeside Field|74
UCLA|UCLA|Bruins|F2A900|2D68C4|F2A900|FFFFFF|Rose Bowl|74
WASH|Washington|Huskies|E8D3A2|33006F|E8D3A2|FFFFFF|Husky Stadium|82
ARIZ|Arizona|Wildcats|FFFFFF|0C234B|AB0520|FFFFFF|Tucson Stadium|80
ASU|Arizona State|Sun Devils|FFC627|8C1D40|FFC627|FFFFFF|Tempe Stadium|82
BAY|Baylor|Bears|FFB81C|154734|FFB81C|FFFFFF|Brazos Stadium|77
WVU|West Virginia|Mountaineers|002855|002855|EAAA00|FFFFFF|Mountaineer Field|73
CIN|Cincinnati|Bearcats|101010|101010|E00122|FFFFFF|Nippert Stadium|78
UCF|UCF|Knights|BA9B37|101010|BA9B37|FFFFFF|Orlando Stadium|74
HOU|Houston|Cougars|C8102E|C8102E|FFFFFF|101010|Houston Stadium|81
KU|Kansas|Jayhawks|0051BA|0051BA|E8000D|FFFFFF|Lawrence Stadium|77
BOIS|Boise State|Broncos|0033A0|0033A0|D64309|FFFFFF|Boise Stadium|81
MEM|Memphis|Tigers|003087|003087|898D8D|FFFFFF|Memphis Stadium|78
TULN|Tulane|Green Wave|FFFFFF|006747|418FDE|FFFFFF|New Orleans Stadium|79
ARMY|Army|Black Knights|D3BC8D|101010|D3BC8D|FFFFFF|Michie Stadium|76
NAVY|Navy|Midshipmen|C5B783|00205B|C5B783|FFFFFF|Annapolis Stadium|78
AF|Air Force|Falcons|FFFFFF|003087|8A8D8F|FFFFFF|Falcon Stadium|71
APP|Appalachian State|Mountaineers|101010|101010|FFCC00|FFFFFF|Boone Stadium|70
LIB|Liberty|Flames|FFFFFF|0A254E|990000|FFFFFF|Lynchburg Stadium|70
JMU|James Madison|Dukes|450084|450084|CBB677|FFFFFF|Harrisonburg Stadium|79
WSU|Washington State|Cougars|5E6A71|981E32|5E6A71|FFFFFF|Pullman Stadium|73
ORST|Oregon State|Beavers|101010|101010|DC4405|FFFFFF|Corvallis Stadium|69
SDSU|San Diego State|Aztecs|A6192E|A6192E|101010|FFFFFF|San Diego Stadium|76
FRES|Fresno State|Bulldogs|DB0032|DB0032|002E6D|FFFFFF|Valley Stadium|73
UNLV|UNLV|Rebels|B10202|B10202|A7A9AC|FFFFFF|Las Vegas Stadium|76
USF|South Florida|Bulls|006747|006747|CFC493|FFFFFF|Tampa Stadium|78
UTSA|UTSA|Roadrunners|FFFFFF|0C2340|F15A22|FFFFFF|San Antonio Dome|73
ECU|East Carolina|Pirates|592A8A|592A8A|FDC82F|FFFFFF|Greenville Stadium|74
MRSH|Marshall|Thundering Herd|00B140|00B140|101010|FFFFFF|Huntington Stadium|70
TOL|Toledo|Rockets|15397F|15397F|FFDA00|FFFFFF|Glass Bowl|73
NDSU|North Dakota State|Bison|FFC72C|0A5640|FFC72C|FFFFFF|Fargo Dome|74
JKST|Jackson State|Tigers|002147|002147|A7A9AC|FFFFFF|Capital City Stadium|67'''
# The last field names the school's picture: HS/img_NAME.gif.
H='''BUFD|Buford|Wolves|00603A|00603A|B08A57|FFFFFF|Phillip Beard Stadium|90|buford-wolves
ALLN|Allen|Eagles|FFFFFF|14284B|C41230|FFFFFF|Eagle Stadium|84|allen-eagles
IMG|IMG Academy|Ascenders|FFFFFF|0B4DB2|101010|FFFFFF|IMG Academy Stadium|88|img-academy-ascenders
CCHS|Columbus|Explorers|FFFFFF|14284B|C8102E|FFFFFF|Tropical Park Stadium|86|columbus-explorers
GORM|Bishop Gorman|Gaels|FFFFFF|1D2A8C|E8641B|FFFFFF|Fertitta Field|88|bishop-gorman-gaels
BOSC|St. John Bosco|Braves|C9A25A|1B2A55|C9A25A|FFFFFF|Panish Family Stadium|90|st-john-bosco-braves
MATD|Mater Dei|Monarchs|FFFFFF|C8102E|75787B|FFFFFF|Santa Ana Stadium|91|mater-dei-monarchs
GRAY|Grayson|Rams|FFFFFF|00482B|BFA04A|FFFFFF|Grayson Community Stadium|89|grayson-rams
CHAN|Chandler|Wolves|FFFFFF|1B3C9C|A7ADB5|FFFFFF|Austin Field|83|chandler-wolves
CORN|Corner Canyon|Chargers|FFFFFF|15223B|A7ADB5|FFFFFF|Corner Canyon Stadium|87|corner-canyon-chargers
DUNC|Duncanville|Panthers|FFFFFF|A6192E|1F5FAE|FFFFFF|Panther Stadium|88|duncanville-panthers
NSHR|North Shore|Mustangs|FFFFFF|C8102E|101010|FFFFFF|Galena Park ISD Stadium|89|north-shore-mustangs
SLC|Southlake Carroll|Dragons|FFFFFF|00713D|101010|FFFFFF|Dragon Stadium|87|southlake-carroll-dragons
DESO|DeSoto|Eagles|00563B|00563B|E8C06A|FFFFFF|Eagle Stadium|86|desoto-eagles
WLAK|Westlake|Chaparrals|FFFFFF|C8102E|1D4ED8|FFFFFF|Chaparral Stadium|86|westlake-chaparrals
STA|St. Thomas Aquinas|Raiders|F2B632|14214B|F2B632|FFFFFF|Brian Piccolo Stadium|87|st-thomas-aquinas-raiders
AHS|American Heritage|Patriots|FFFFFF|101010|F2D21B|FFFFFF|American Heritage Field|85|american-heritage-patriots
CHMA|Chaminade-Madonna|Lions|FFFFFF|14335F|C8102E|FFFFFF|Vince Zappone Field|87|chaminade-madonna-lions
DLS|De La Salle|Spartans|FFFFFF|006B3F|A7ADB5|FFFFFF|Owen Owens Field|86|de-la-salle-spartans
SCAN|Sierra Canyon|Trailblazers|FFFFFF|153E73|75787B|FFFFFF|Sierra Canyon Field|85|sierra-canyon-trailblazers
BERG|Bergen Catholic|Crusaders|FFFFFF|C8102E|F2B632|FFFFFF|Bergen Catholic Field|86|bergen-catholic-crusaders
DBP|Don Bosco Prep|Ironmen|FFFFFF|7A1F35|A7ADB5|FFFFFF|Granatell Stadium|84|don-bosco-prep-ironmen
SJP|St. Joseph's Prep|Hawks|A7ADB5|8C1530|A7ADB5|FFFFFF|St. Joseph's Prep Field|87|st-josephs-prep-hawks
MASS|Massillon|Tigers|F26522|101010|F26522|FFFFFF|Paul Brown Tiger Stadium|84|washington-tigers
EDS|St. Edward|Eagles|F2B632|006341|F2B632|FFFFFF|First Federal Lakewood Stadium|85|st-edward-eagles
STX|St. Xavier|Bombers|FFFFFF|0B3A8C|A7ADB5|FFFFFF|RDI Stadium|84|st-xavier-bombers
HOOV|Hoover|Buccaneers|FFFFFF|101010|E8501B|FFFFFF|Buccaneer Stadium|85|hoover-buccaneers
THOM|Thompson|Warriors|FFFFFF|B01C2E|3A3D42|FFFFFF|Warrior Stadium|88|thompson-warriors
LAKE|Lakeland|Dreadnaughts|FFFFFF|101010|F57F20|FFFFFF|Bryant Stadium|86|lakeland-dreadnaughts
VALD|Valdosta|Wildcats|F2A900|101010|F2A900|FFFFFF|Bazemore-Hyder Stadium|85|valdosta-wildcats
CARR|Carrollton|Trojans|FFFFFF|101010|C39A3B|FFFFFF|Grisham Stadium|87|carrollton-trojans
KATY|Katy|Tigers|FFFFFF|C8102E|A7ADB5|FFFFFF|Legacy Stadium|88|katy-tigers'''
def rgb(h): return [int(h[i:i+2],16)/255 for i in (0,2,4)]
def far(a,b): return sum(abs(x-y) for x,y in zip(rgb(a),rgb(b)))
W='F4F5F6'; K='141416'
def pick(back,l,d=0.8): return next(c for c in l+['FFFFFF','101012'] if far(c,back)>d)
def seen(im,back):
    """How well a picture shows on a color: the part of it that is clearly another color."""
    b=rgb(back); px=[p for p in im.resize((48,48)).getdata() if p[3]>200]; return sum(sum(abs(p[i]/255-b[i]) for i in range(3))>0.55 for p in px)/max(1,len(px))
# Letters with nothing white in them: the white inside goes too.
HOLES={'bergen-catholic-crusaders','img-academy-ascenders','st-john-bosco-braves','st-thomas-aquinas-raiders','mater-dei-monarchs','sierra-canyon-trailblazers','dematha-stags'}
def logo(path,name):
    """Cuts a school's picture out of its plain background."""
    im=Image.open(path).convert('RGB'); k=max(1,600//max(im.size)); im=im.resize((im.width*k,im.height*k),Image.LANCZOS) if k>1 else im; im.thumbnail((640,640),Image.LANCZOS)
    w,h=im.size; px=im.load(); back=px[1,1]; far=lambda p: max(abs(p[i]-back[i]) for i in range(3)); a=Image.new('L',im.size,255); al=a.load()
    if name in HOLES: todo=[(x,y) for x in range(w) for y in range(h) if far(px[x,y])<60]
    else:
        seen=set(); todo=[]; l=[(x,y) for x in range(w) for y in (0,h-1)]+[(x,y) for x in (0,w-1) for y in range(h)]
        while l:
            p=l.pop()
            if p in seen or not(0<=p[0]<w and 0<=p[1]<h) or far(px[p])>=60: continue
            seen.add(p); todo.append(p); l+=[(p[0]+1,p[1]),(p[0]-1,p[1]),(p[0],p[1]+1),(p[0],p[1]-1)]
    for p in todo: al[p]=0
    from PIL import ImageFilter
    a=a.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8)); im.putalpha(a); im=im.crop(a.getbbox()); im.thumbnail((290,290),Image.LANCZOS); o=Image.new('RGBA',(300,300)); o.paste(im,((300-im.width)//2,(300-im.height)//2)); return o.quantize(255,method=Image.Quantize.FASTOCTREE)
def main(src,high_src):
    o=['# More colleges, then the high schools: lines like those of college.txt. Written by tools/more.py.']
    for n,l in enumerate((C+'\n'+H).split('\n')):
        f=l.split('|'); k,city,name,sh,j,c2,c3,place,rate=f[:9]; high=len(f)>9
        if not high:
            im=[Image.open(f'{src}/{k}-{x}.png').convert('RGBA') for x in 'nd']
            for i,x in zip(im,'nd'): i=i.copy(); i.thumbnail((300,300)); i.quantize(255,method=Image.Quantize.FASTOCTREE).save(f'assets/more/{k}-{x}.png',optimize=True)
            art=''.join('n' if seen(im[0],b)>=seen(im[1],b)-0.05 else 'd' for b in ('14161E',sh,'2F6B2F'))
        else: art='nnn'; logo(f'{high_src}/img_{f[9]}.gif',f[9]).save(f'assets/more/{k}-n.png',optimize=True)
        nu=pick(j,[c2 if n%3 else 'FFFFFF',c3,c2],0.9); e=pick(j,[c2,c3],0.5); s1=pick(j,[c2,c3],0.6); s2=pick(s1,[c3,c2,j],0.5); pa=[ 'FFFFFF',c2 if far(c2,j)>0.7 else 'FFFFFF',j,'FFFFFF'][n%4]; ps=pick(pa,[j,c2],0.6); so=[j,s1,j][n%3]
        al=c2 if far(c2,j)>0.7 and far(c2,W)>0.5 else (K if far(j,K)>0.6 else 'A9AEB5'); mk=pick(sh,[c2,c3,j],0.5); st='-' if n%3==0 else pick(sh,[j,c2,c3],0.6)
        m=j if far(j,W)>0.9 else (al if far(al,W)>0.9 else c3 if far(c3,W)>0.9 else K); away=[m,pick(m,[e,s1,s2]),m,pick(m,[s1,s2,e]),pa if far(pa,W)>0.35 else W,pick(pa,[m,ps]),m]
        an=pick(al,[j,'FFFFFF']); alt=[al,an,pick(al,[j,e]),an,al,an,al,al if far(al,'FFFFFF')<2.6 else sh,'-',an,str((n+2)%5),str(n%5),'0']
        dark=K if far(j,K)>0.6 and far(al,K)>0.5 else (al if far(al,j)>0.7 and far(al,W)>0.7 else '3C3F46'); hi=pick(dark,[j,s1,s2,e,al],0.9); riv=[dark,hi,pick(dark,[W]),hi,dark,hi,dark,dark,hi,hi,['0','2','3','4'][n%4],str((n+1)%5),str([1,5,4,6,8,3,2,7][n%8])]
        r1=pick(j,[nu,s1,s2],0.9); rush=[j,r1,pick(j,[e,s2]),j,r1,'0']
        o.append('|'.join([k,city,name,'American East',sh,st,mk,j,nu,e,s1,s2,pa,ps,so]+away+['n',place,'dome' if 'Dome' in place or 'Arena' in place else 'open',['ends','corner'][n%2],['grass','turf'][n%2],'1' if high else '2',j if far(j,K)>0.3 else c2,rate,f'{n*7%6},{n*5%7}',art,' '.join(alt),' '.join(riv),' '.join(rush)]))
    open('assets/more.txt','w').write('\n'.join(o)+'\n')
if __name__=='__main__': main(sys.argv[1],sys.argv[2])
