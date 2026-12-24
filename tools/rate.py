"""Rates every man on the rosters from what he has really done, and adds it to assets/rosters.txt.
Needs these from nflverse-data in one folder: roster_2026, stats_player_reg_*, snap_counts_*, combine, advstats_season_*, ngs_* (csv).
    python3 -I tools/rate.py FOLDER ROSTER.csv assets/rosters.txt
"""
import csv, gzip, math, sys, collections
D, ROS, OUT = sys.argv[1:4]
NOW = 2026; WHEN = {2026: 1.0, 2025: 0.6, 2024: 0.3}
STATS = 'SPD ACC AGI COD STR JMP STA INJ AWR THP SAC MAC DAC TUP CAR BTK TRK JKM SPM SFA CTH SPC RTE RLS TAK POW PUR BSH MCV ZCV PBK RBK KPW KAC'.split()
def num(x):
    try: v = float(x); return v if v == v else None
    except (TypeError, ValueError): return None
def rows(n):
    p = f'{D}/{n}'; f = gzip.open(p, 'rt') if n.endswith('gz') else open(p); return csv.DictReader(f)
# --- what he has done, newest season counting most ---
S = collections.defaultdict(lambda: collections.defaultdict(float))
for y, w in WHEN.items():
    for r in rows(f'stats_player_reg_{y}.csv'):
        s = S[r['player_id']]
        for k, v in r.items():
            v = num(v)
            if v is None or k == 'season': continue
            if k == 'passing_cpoe': s['cpoe'] += v * w * (num(r['attempts']) or 0)
            elif k == 'fg_long' or k == 'pt_long': s[k] = max(s[k], v)
            else: s[k] += v * w
ADV = collections.defaultdict(lambda: collections.defaultdict(float))
for n in ('def', 'rush', 'rec'):
    best = {}
    for r in rows(f'advstats_season_{n}.csv'):
        y = int(num(r['season']) or 0)
        if y in WHEN and (num(r['g']) or 0) >= (num(best.get((r['pfr_id'], y), {}).get('g')) or 0): best[(r['pfr_id'], y)] = r
    for (i, y), r in best.items():
        for k in {'def': 'int tgt cmp yds td bltz hrry qbkd sk prss comb m_tkl g', 'rush': 'att yds yac brk_tkl', 'rec': 'tgt rec yds yac brk_tkl drop'}[n].split(): ADV[i][f'{n}_{k}'] += (num(r.get(k)) or 0) * WHEN[y]
for r in rows('advstats_season_pass.csv'):
    y = int(num(r['season']) or 0)
    if y in WHEN:
        for k in ('pass_attempts', 'bad_throws', 'times_pressured', 'on_tgt_throws'): ADV[r['pfr_id']]['pass_' + k] += (num(r.get(k)) or 0) * WHEN[y]
N = collections.defaultdict(lambda: collections.defaultdict(float))
for n, ks, by in (('receiving', ('avg_separation', 'avg_yac_above_expectation'), 'targets'), ('rushing', ('rush_yards_over_expected_per_att',), 'rush_attempts')):
    for r in rows(f'ngs_{n}.csv.gz'):
        y = int(r['season'])
        if y in WHEN and r['week'] == '0' and r['season_type'] == 'REG':
            w = (num(r[by]) or 0) * WHEN[y]
            for k in ks:
                v = num(r[k])
                if v is not None: N[r['player_gsis_id']][k] += v * w; N[r['player_gsis_id']][k + '#'] += w
SN = collections.defaultdict(lambda: collections.defaultdict(float))
for y in (2026, 2025):
    for r in rows(f'snap_counts_{y}.csv'):
        if r['game_type'] == 'REG': s = SN[r['pfr_player_id']]; s['n'] += WHEN[y]; s['o'] += WHEN[y] * num(r['offense_pct']); s['d'] += WHEN[y] * num(r['defense_pct']); s['snaps'] += WHEN[y] * (num(r['offense_snaps']) + num(r['defense_snaps'])); s[f'g{y}'] += 1
C, CN = {}, {}
for r in rows('combine.csv'):
    if r['pfr_id']: C[r['pfr_id']] = r
    CN[(r['player_name'].lower(), r['season'])] = r
info = {}
for r in csv.DictReader(open(ROS)): info[(r['team'], r['jersey_number'], r['last_name'])] = r
SIDE = {'LT': 'T', 'RT': 'T', 'LG': 'G', 'RG': 'G'}
START = {'QB': 32, 'RB': 34, 'WR': 84, 'TE': 36, 'T': 64, 'G': 64, 'C': 32, 'DE': 70, 'DT': 66, 'LB': 76, 'CB': 84, 'S': 68, 'K': 32, 'P': 32}
TOP = {'K': 90, 'P': 90}
men = []; head = None; miss = 0
for l in open(OUT):
    if l.startswith('#'): head = l; continue
    f = l.rstrip('\n').split('|')[:11]; f += [''] * (11 - len(f)); r = info.get((f[0], f[3], f[5]))
    if not r: miss += 1; r = collections.defaultdict(str)
    g, p = r['gsis_id'], r['pfr_id']; m = dict(f=f, pos=SIDE.get(f[1], f[1]), depth=int(f[2]), inch=int(f[6]), lb=int(f[7]), yrs=int(f[8]), pick=int(f[9]), s=S.get(g, collections.defaultdict(float)), a=ADV.get(p, collections.defaultdict(float)) if p else collections.defaultdict(float), n=N.get(g, collections.defaultdict(float)), sn=SN.get(p, collections.defaultdict(float)) if p else collections.defaultdict(float))
    m['c'] = (C.get(p) if p else None) or CN.get((f'{f[4]} {f[5]}'.lower(), r['entry_year'] or '')) or CN.get(((r['full_name'] or '').lower(), r['entry_year'] or '')) or {}
    b = r['birth_date']; m['age'] = (NOW + 0.98 - int(b[:4]) - int(b[5:7]) / 12) if b else 23 + m['yrs']; men.append(m)
print('men', len(men), 'not matched', miss, 'with a 40 time', sum(bool(num(m['c'].get('forty'))) for m in men), 'with snaps', sum(m['sn']['n'] > 0 for m in men))
by = collections.defaultdict(list)
for m in men: by[m['pos']].append(m)
def per(a, b, mean, k): return (a + mean * k) / (b + k)      # a little work says little: pulled toward the usual
def rank(group, key):
    """0 to 1: where each stands among the men who play his position."""
    v = [key(m) for m in group]; o = sorted(x for x in v if x is not None); out = []
    import bisect
    for x in v: out.append(None if x is None or len(o) < 5 else (bisect.bisect_left(o, x) + bisect.bisect_right(o, x)) / 2 / len(o))
    return out
def games(m): return max(m['s']['games'], 0.0)
def rate(a, b, k):
    """a per b, against everyone's usual rate."""
    def make(group):
        A = sum(a(m) for m in group); B = sum(b(m) for m in group); u = A / max(B, 1e-9); return lambda m: per(a(m), b(m), u, k)
    return make
s = lambda k: (lambda m: m['s'][k]); a = lambda k: (lambda m: m['a'][k]); g = games
snaps = lambda m: m['sn']['snaps']; neg = lambda f: (lambda group: (lambda h: (lambda m: -h(m)))(f(group)))
drop = lambda m: m['s']['attempts'] + m['s']['sacks_suffered']; tack = lambda m: m['a']['def_comb'] + m['a']['def_m_tkl']
def avg(k, r):
    def make(group):
        A = sum(m['n'][k] for m in group); B = sum(m['n'][k + '#'] for m in group); u = A / max(B, 1e-9); return lambda m: per(m['n'][k], m['n'][k + '#'], u, r)
    return make
vol = lambda k, y=7: rate(k, g, y * 0.35)
OFF = lambda _: (lambda m: per(m['sn']['o'], m['sn']['n'], 0.1, 2.0)); DEF = lambda _: (lambda m: per(m['sn']['d'], m['sn']['n'], 0.1, 2.0))
tkl = rate(lambda m: m['s']['def_tackles_solo'] + 0.5 * m['s']['def_tackle_assists'] + 0.5 * m['s']['def_tackles_with_assist'], snaps, 250)
press = rate(a('def_prss'), snaps, 250); sack = rate(s('def_sacks'), snaps, 350); hits = rate(s('def_qb_hits'), snaps, 300); tfl = rate(s('def_tackles_for_loss'), snaps, 300)
yds_t = neg(rate(a('def_yds'), a('def_tgt'), 45)); td_t = neg(rate(a('def_td'), a('def_tgt'), 60)); cmp_t = neg(rate(a('def_cmp'), a('def_tgt'), 50)); ball = rate(lambda m: m['s']['def_pass_defended'] + 2.2 * m['s']['def_interceptions'], snaps, 400); few = neg(rate(a('def_tgt'), snaps, 300)); sure = neg(rate(a('def_m_tkl'), tack, 30))
MADE = { # what each is judged on, how much
 'QB': [(rate(s('passing_epa'), drop, 220), 5), (rate(s('cpoe'), s('attempts'), 220), 2.5), (rate(s('passing_yards'), s('attempts'), 220), 1.5), (vol(s('passing_yards'), 14), 2.5), (rate(lambda m: m['s']['passing_tds'] - 1.4 * m['s']['passing_interceptions'], s('attempts'), 250), 2), (rate(s('rushing_epa'), g, 8), 1), (OFF, 2)],
 'RB': [(vol(lambda m: m['s']['rushing_yards'] + 0.8 * m['s']['receiving_yards']), 5), (avg('rush_yards_over_expected_per_att', 90), 2.5), (rate(s('rushing_yards'), s('carries'), 110), 1.5), (rate(a('rush_brk_tkl'), a('rush_att'), 90), 1.5), (vol(lambda m: m['s']['rushing_tds'] + m['s']['receiving_tds']), 1.2), (OFF, 2)],
 'WR': [(vol(s('receiving_yards')), 6), (rate(s('receiving_yards'), s('targets'), 60), 1), (rate(s('receiving_epa'), s('targets'), 70), 1.5), (vol(s('targets')), 1.5), (avg('avg_separation', 70), 0.8), (vol(s('receiving_tds')), 1.0), (OFF, 1.5)],
 'TE': [(vol(s('receiving_yards')), 6), (rate(s('receiving_epa'), s('targets'), 60), 1.2), (vol(s('receiving_tds')), 1), (OFF, 3)],
 'T': [(OFF, 6), (neg(rate(s('penalties'), snaps, 500)), 0.8)], 'G': [(OFF, 6), (neg(rate(s('penalties'), snaps, 500)), 0.8)], 'C': [(OFF, 6), (neg(rate(s('penalties'), snaps, 500)), 0.8)],
 'DE': [(press, 4), (vol(a('def_prss')), 2.5), (sack, 1.5), (vol(s('def_sacks')), 2.5), (hits, 1), (tfl, 1), (DEF, 2.5)],
 'DT': [(press, 3), (vol(a('def_prss')), 2), (vol(s('def_sacks')), 1.5), (tfl, 1.5), (tkl, 1), (hits, 1), (DEF, 3)],
 'LB': [(vol(lambda m: m['s']['def_tackles_solo'] + 0.5 * m['s']['def_tackle_assists']), 3.5), (tfl, 1.5), (vol(s('def_sacks')), 0.8), (yds_t, 1.5), (ball, 1.2), (sure, 1.2), (DEF, 3.5)],
 'CB': [(yds_t, 3), (cmp_t, 1.5), (td_t, 1), (ball, 2), (vol(s('def_pass_defended')), 1), (few, 1.5), (DEF, 4)],
 'S': [(yds_t, 2), (td_t, 1), (ball, 2), (vol(s('def_interceptions')), 0.8), (vol(lambda m: m['s']['def_tackles_solo'] + 0.5 * m['s']['def_tackle_assists']), 1.5), (sure, 1), (few, 0.8), (DEF, 4)],
 'K': [(rate(s('fg_made'), s('fg_att'), 12), 4), (vol(lambda m: m['s']['fg_made_50_59'] + 1.5 * m['s']['fg_made_60_']), 2), (rate(s('pat_made'), s('pat_att'), 15), 1), (vol(s('fg_made')), 1)],
 'P': [(rate(s('pt_net_yards'), s('pt_att'), 15), 4), (rate(s('pt_inside_20'), s('pt_att'), 15), 2)] }
for pos, grp in by.items():
    tot = [0.0] * len(grp); w = 0.0
    for make, k in MADE.get(pos, []):
        for i, x in enumerate(rank(grp, make(grp))): tot[i] += (0.5 if x is None else x) * k
        w += k
    done = [t / max(w, 1) for t in tot]; line = pos in ('T', 'G', 'C')
    for m, q in zip(grp, done):
        # What was expected of him says something until he has played enough, and always more where nothing is counted.
        hope = 1.0 - (min(m['pick'], 260) / 260) ** 0.6; place = {1: 0.80, 2: 0.45, 3: 0.25}.get(m['depth'], 0.12); prior = 0.45 * hope + 0.55 * place
        seen = min(1.0, m['sn']['snaps'] / 700) if pos not in ('K', 'P') else min(1.0, games(m) / 10); trust = (0.62 if line else 0.88) * seen
        kept = min(m['yrs'], 9) / 9 if line else 0.5
        m['q'] = trust * q + (1 - trust) * prior + (0.10 * (kept - 0.4) if line else 0.0) - max(0.0, m['age'] - 33) * 0.008 * (pos not in ('QB', 'K', 'P'))
    grp.sort(key=lambda m: -m['q']); n = START.get(pos, 40)
    # Half by where he ranks, half by how far ahead of the rest he is.
    lead = [m['q'] for m in grp]; top, cut = sum(lead[:3]) / 3, lead[min(n, len(grp)) - 1]
    for i, m in enumerate(grp):
        x = i / n; r1 = 96.5 - 21.5 * min(x, 1.0) ** 0.62 if x <= 1 else 75.0 - 15.0 * min(1.0, (i - n) / max(len(grp) - n, 1)) ** 0.8
        z = (m['q'] - cut) / max(top - cut, 1e-6); r2 = 75.0 + 20.5 * z if z >= 0 else 75.0 + 13.0 * max(z, -1.3); m['ovr'] = 0.5 * r1 + 0.5 * r2
        if pos == 'LS': m['ovr'] = 62 + 12 * (1 - i / len(grp))
        if pos in TOP: m['ovr'] = 62 + (m['ovr'] - 58) * (TOP[pos] - 62) / 40
        m['ovr'] = max(55, min(99, m['ovr'])); m['at'] = 1 - i / len(grp)
# --- body: what the watch and the tape said ---
def fit(grp, key, x):
    pts = [(x(m), num(m['c'].get(key))) for m in grp if num(m['c'].get(key))]
    if len(pts) < 6: return None
    mx = sum(p[0] for p in pts) / len(pts); my = sum(p[1] for p in pts) / len(pts); sx = sum((p[0] - mx) ** 2 for p in pts); b = sum((p[0] - mx) * (p[1] - my) for p in pts) / max(sx, 1e-6); return lambda v: my + b * (v - mx)
USUAL = {'forty': 4.75, 'vertical': 32, 'broad_jump': 115, 'cone': 7.2, 'shuttle': 4.4, 'bench': 20}
clip = lambda v, lo=20, hi=99: max(lo, min(hi, v))
def body(m, grp, lines):
    old = max(0.0, m['age'] - 28.5)
    def got(k): v = num(m['c'].get(k)); f = lines[k]; return v if v else (f(m['lb']) if f else USUAL[k])
    fo, ve, br, co, sh, be = (got(k) for k in USUAL); bench = num(m['c'].get('bench'))
    ex = (m['ovr'] - 75) * 0.10
    return dict(SPD=clip(92 - (fo - 4.40) * 41 - old * 0.7 + (0 if num(m['c'].get('forty')) else ex)), ACC=clip(92 - (fo - 4.40) * 32 + (br - 122) * 0.18 - old * 0.6 + ex), AGI=clip(89 - (co - 6.85) * 24 - old * 0.6 + ex), COD=clip(88 - (sh - 4.15) * 44 - old * 0.6 + ex), JMP=clip(88 + (ve - 36) * 1.7 - old * 0.6), STR=clip(63 + (m['lb'] - 200) * 0.19 + ((bench if bench else be) - 18) * 0.55 + ex * 1.5), STA=clip(84 + 10 * (per(max(m['sn']['o'], m['sn']['d']), m['sn']['n'], 0.3, 2) - 0.5)), INJ=clip(74 + 18 * min(1, (m['sn']['g2026'] + m['sn']['g2025']) / 31)), AWR=clip(m['ovr'] - 3 + min(m['yrs'], 8) * 0.7))
LOW = {'QB': 'CAR 58 BTK 52 TRK 48 JKM 55 SPM 50 SFA 50 CTH 40', 'RB': 'RBK 45 PBK 52 SPC 58 RLS 55', 'WR': 'BTK 60 TRK 45 SFA 52 CAR 68 RBK 45 PBK 40', 'TE': 'JKM 55 SPM 50 CAR 66', 'CB': 'CTH 60 BSH 42', 'S': 'CTH 60 BSH 48', 'LB': 'CTH 52', 'DE': 'CTH 35 ZCV 45 MCV 40', 'DT': 'CTH 30 ZCV 35 MCV 30'}
# rating: how it leans on his overall, then the number that sets it apart from his overall
ONE = lambda f: f
SKILL = {
 'QB': {'THP': (0, rate(s('passing_air_yards'), s('attempts'), 200)), 'SAC': (1, rate(a('pass_on_tgt_throws'), a('pass_pass_attempts'), 200)), 'MAC': (0, rate(s('cpoe'), s('attempts'), 200)), 'DAC': (-2, rate(s('passing_20'), s('attempts'), 250)), 'TUP': (0, neg(rate(s('sacks_suffered'), a('pass_times_pressured'), 60)))},
 'RB': {'CAR': (4, neg(rate(s('rushing_fumbles'), s('carries'), 200))), 'BTK': (1, rate(a('rush_brk_tkl'), a('rush_att'), 90)), 'TRK': (0, lambda grp: (lambda m: m['lb'] * 0.01 + rate(a('rush_yac'), a('rush_att'), 90)(grp)(m))), 'JKM': (0, lambda grp: (lambda m: avg('rush_yards_over_expected_per_att', 90)(grp)(m) - (m['lb'] - 205) * 0.02)), 'SPM': (-3, lambda grp: (lambda m: -m['lb'])), 'SFA': (-2, lambda grp: (lambda m: m['lb'])), 'CTH': (-10, vol(s('receiving_yards'))), 'RTE': (-16, vol(s('receiving_yards')))},
 'WR': {'CTH': (2, rate(lambda m: m['s']['receptions'] - m['a']['rec_drop'] * 2, s('targets'), 60)), 'SPC': (0, rate(s('receiving_40'), s('targets'), 80)), 'RTE': (0, avg('avg_separation', 60)), 'RLS': (0, rate(s('receiving_air_yards'), s('targets'), 60)), 'JKM': (-3, avg('avg_yac_above_expectation', 60)), 'SPM': (-8, None)},
 'TE': {'CTH': (2, rate(lambda m: m['s']['receptions'] - m['a']['rec_drop'] * 2, s('targets'), 50)), 'SPC': (-2, rate(s('receiving_20'), s('targets'), 70)), 'RTE': (-3, avg('avg_separation', 60)), 'RLS': (-6, vol(s('receiving_yards'))), 'BTK': (-3, rate(a('rec_yac'), a('rec_rec'), 40)), 'TRK': (-6, lambda grp: (lambda m: m['lb'])), 'SFA': (-6, None), 'RBK': (-12, lambda grp: (lambda m: m['lb'])), 'PBK': (-14, lambda grp: (lambda m: m['lb']))},
 'T': {'PBK': (1, None), 'RBK': (0, lambda grp: (lambda m: m['lb']))}, 'G': {'PBK': (-1, None), 'RBK': (2, lambda grp: (lambda m: m['lb']))}, 'C': {'PBK': (0, None), 'RBK': (0, lambda grp: (lambda m: m['lb']))},
 'DE': {'TAK': (-3, sure), 'POW': (-1, sack), 'PUR': (0, tkl), 'BSH': (1, press)}, 'DT': {'TAK': (-3, sure), 'POW': (0, sack), 'PUR': (-8, tkl), 'BSH': (2, press)},
 'LB': {'TAK': (3, sure), 'POW': (0, tfl), 'PUR': (2, tkl), 'BSH': (-4, tfl), 'MCV': (-12, yds_t), 'ZCV': (-5, ball)},
 'CB': {'TAK': (-18, sure), 'POW': (-24, tkl), 'PUR': (-14, tkl), 'MCV': (1, yds_t), 'ZCV': (0, ball)}, 'S': {'TAK': (-3, sure), 'POW': (-4, tkl), 'PUR': (0, tkl), 'MCV': (-10, yds_t), 'ZCV': (2, ball)},
 'K': {'KPW': (4, vol(lambda m: m['s']['fg_long'] / 3)), 'KAC': (2, rate(s('fg_made'), s('fg_att'), 12))}, 'P': {'KPW': (3, rate(s('pt_yards'), s('pt_att'), 15)), 'KAC': (2, rate(s('pt_inside_20'), s('pt_att'), 15))} }
for pos, grp in by.items():
    lines = {k: fit(grp, k, lambda m: m['lb']) for k in USUAL}
    for m in grp:
        r = {k: 30.0 for k in STATS}; r.update(body(m, grp, lines)); l = LOW.get(pos, '').split(); r.update({l[i]: float(l[i + 1]) for i in range(0, len(l), 2)}); m['r'] = r
        if pos in ('T', 'G', 'C'): r['AGI'] -= 4
    for k, (off, make) in SKILL.get(pos, {}).items():
        x = rank(grp, make(grp)) if make else [None] * len(grp)
        for m, q in zip(grp, x): m['r'][k] = clip(m['ovr'] + off + (0 if q is None else (q - m['at']) * 16 + (q - 0.5) * 5))
    if pos == 'QB':
        for m in grp: m['r']['THP'] = clip(max(m['r']['THP'], 82) + 4); run = min(1.0, m['s']['rushing_yards'] / max(games(m), 1) / 40); m['r']['SPD'] = clip(m['r']['SPD'] + 4 * run); m['r']['JKM'] += 25 * run; m['r']['BTK'] += 18 * run
order = {id(m): i for i, m in enumerate(men)}
with open(OUT, 'w') as o:
    o.write(head.split('|skin')[0] + '|skin|overall|' + ' '.join(STATS) + ' (from nflverse-data, 24 December 2026; ratings worked out by tools/rate.py)\n')
    for m in sorted(men, key=lambda m: order[id(m)]): o.write('|'.join(m['f']) + f"|{round(m['ovr'])}|" + ' '.join(str(round(clip(m['r'][k]))) for k in STATS) + '\n')
for pos, grp in by.items(): print(pos, len(grp), ', '.join(f"{m['f'][4][0]}.{m['f'][5]} {m['f'][0]} {round(m['ovr'])}" for m in sorted(grp, key=lambda m: -m['ovr'])[:12]))
for w in (('DET', '55'), ('DET', '97'), ('GB', '8'), ('BUF', '17'), ('BAL', '22'), ('DET', '0'), ('MIN', '18')):
    for m in men:
        if (m['f'][0], m['f'][3]) == w: print(m['f'][4], m['f'][5], m['pos'], round(m['ovr']), {k: round(v) for k, v in m['r'].items() if v > 45})
