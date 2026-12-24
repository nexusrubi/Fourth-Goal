import csv,collections,re
rows=list(csv.DictReader(open('dl/roster_2026.csv')))
print(collections.Counter(r['status'] for r in rows), collections.Counter(r['week'] for r in rows))
new=None; dc=collections.defaultdict(dict)
R=list(csv.DictReader(open('dl/depth_charts_2026.csv')))
last={}
for r in R: last[r['team']]=max(last.get(r['team'],''),r['dt'])
for r in R:
    if r['dt']==last[r['team']]: 
        k=dc[r['team']].setdefault(r['gsis_id'],(99,''))
        A=r['pos_abb']; A=({'WLB':'EDGE','SLB':'EDGE','LDE':'DT','RDE':'DT'} if '3-4' in r['pos_grp'] else {}).get(A,A); v=(int(r['pos_rank']),A)
        if v[0]<k[0] and r['pos_abb'] not in('PR','KR','H','LS','PK','P') : dc[r['team']][r['gsis_id']]=v
        elif k[0]==99 and r['pos_abb'] in('PK','P'): dc[r['team']][r['gsis_id']]=v
print(collections.Counter(v[1] for t in dc.values() for v in t.values()).most_common(40)); print(sorted(dc))
G={'LDE':'DE','RDE':'DE','LDT':'DT','RDT':'DT','NT':'DT','WLB':'LB','SLB':'LB','MLB':'LB','LILB':'LB','RILB':'LB','LCB':'CB','RCB':'CB','NB':'CB','SS':'S','FS':'S','PK':'K','FB':'RB','G':'LG','T':'LT','OT':'LT','OG':'LG','DL':'DE','OLB':'DE','EDGE':'DE','DB':'CB','ILB':'LB','HB':'RB','OL':'LG','SAF':'S'}
SK=dict(csv.reader(open('dl/skin3.csv')))
out=[]; n=collections.Counter()
for r in rows:
    if r['status'] not in('ACT','INA') or not r['jersey_number']: continue
    d=dc[r['team']].get(r['gsis_id'])
    p=(d[1] if d else '') or r['depth_chart_position'] or r['position']; p=G.get(p,p)
    if d and d[1] in('LOLB','ROLB'): p='DE'
    p=G.get(p,p)
    fb=bool(d and d[1]=='FB') or r['depth_chart_position']=='FB'
    out.append((r['team'],p,(d[0]+(4 if fb else 0)) if d else 9,int(r['jersey_number']),r['football_name'] or r['first_name'],r['last_name'],int(float(r['height'] or 73)),int(float(r['weight'] or 210)),int(float(r['years_exp'] or 0)),int(float(r['draft_number'] or 260)),SK.get(r['gsis_id'],''))); n[(r['team'])]+=1
print(n); print(collections.Counter(o[1] for o in out))
out.sort(key=lambda o:(o[0],o[1],o[2],-o[8]))
open('/home/user/fourth-goal/assets/rosters.txt','w').write('# team|position|depth|number|first|last|inches|pounds|years|draft pick|skin (from nflverse-data, 24 December 2026)\n'+''.join('|'.join(map(str,o))+'\n' for o in out))
for t in('GB','DET'): print([f"{o[1]}{o[2]} {o[5]}" for o in out if o[0]==t and o[2]<=2])
