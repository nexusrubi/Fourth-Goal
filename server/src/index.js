// Fourth & Goal online: accounts, profiles, and the teams people share.
// No email is asked for. Passwords and login tokens are only kept scrambled; a recovery code gets someone back in.
//
// POST /play {how: any|ranked|server|friend|join|still|stop, ver, room} -> {room,ticket,host,quarter}, then a web socket at /room/ROOM?t=TICKET
// GET /servers  POST /servers {name,quarter}   GET|DELETE /servers/CODE   POST /servers/CODE/join|leave|kick {user}
// GET /ranks -> the best    POST /buy {item} -> {me}
// POST /signup {user,pass}                  -> {token,code,me}     POST /login {user,pass}        -> {token,me}
// POST /reset {user,code,pass}              -> {token,code,me}     POST /logout
// GET /me   PATCH /me {bio,color,photo,fav,level,wins,games}       POST /me/delete {pass}
// GET /users/NAME                           -> a profile and its teams      POST /users/NAME/report
// GET /teams?sort=new|top&q=&page=0&college=0|1        GET /teams/ID -> {code}     POST /teams {code,city,name,ab,main,second,rate,college}
// DELETE /teams/ID   POST /teams/ID/report
// Logged in means the header "authorization: Bearer TOKEN". The secret ADMIN, if set, can be used as a token to take things down.
import { DurableObject } from "cloudflare:workers";

const HEAD = { "content-type": "application/json", "access-control-allow-origin": "*", "access-control-allow-headers": "content-type,authorization", "access-control-allow-methods": "GET,POST,PATCH,DELETE,OPTIONS", "access-control-max-age": "86400", "cache-control": "no-store" };
const say = (x, status = 200) => new Response(JSON.stringify(x), { status, headers: HEAD });
const no = (status, error) => say({ error }, status);
/** What the shop sells, in coins. The game knows the names. */
const SHOP = { "sleeve:16": 600, "sleeve:17": 500, "sleeve:18": 450, "sleeve:19": 900, "glove:17": 600, "glove:18": 450, "glove:19": 550, "glove:20": 1000, "boot:10": 800, "boot:11": 1200, "boot:12": 600, "boot:13": 700, "mouth:13": 1500, "mouth:14": 500, "mouth:15": 600, "mouth:16": 400, "calf:9": 400, "calf:10": 450, "calf:11": 500, "visor:8": 500, "visor:9": 500, "visor:10": 650 };
/** Twenty ranks of a hundred points each: Bronze 1 to Diamond 4. */
const TOP = 1999, GAMES = 1000;
const PAGE = 24, MOST = 600_000, PHOTO = 60_000, REPORTS = 3, HOUR = 36e5, DAY = 864e5;

export default {
  async fetch(q, env) {
    if (q.method === "OPTIONS") return new Response(null, { status: 204, headers: HEAD });
    if (new URL(q.url).pathname === "/") return say({ ok: true, game: "Fourth & Goal", accounts: true });
    if (Number(q.headers.get("content-length") || 0) > MOST + 5000) return no(413, "That is too big. Try smaller pictures.");
    const board = env.BOARD.get(env.BOARD.idFromName("all")), room = new URL(q.url).pathname.match(/^\/room\/([A-Z0-9]{5,12})$/);
    if (room) {
      if (q.headers.get("upgrade") !== "websocket") return no(426, "This is where games meet.");
      const who = await board.redeem(new URL(q.url).searchParams.get("t") || "", room[1]); if (!who) return no(401, "That ticket is used up. Try again.");
      const h = new Headers(q.headers); h.set("x-who", encodeURIComponent(JSON.stringify(who))); return env.ROOM.get(env.ROOM.idFromName(room[1])).fetch(new Request(q, { headers: h }));
    }
    try { return await board.fetch(q); } catch (e) { console.error(e); return no(500, "Something went wrong. Try again."); }
  },
};

const text = new TextEncoder(), b16 = (a) => [...new Uint8Array(a)].map((b) => b.toString(16).padStart(2, "0")).join("");
const hash = async (s) => b16(await crypto.subtle.digest("SHA-256", text.encode(s)));
const scramble = async (pass, salt) => b16(await crypto.subtle.deriveBits({ name: "PBKDF2", hash: "SHA-256", salt: text.encode(salt), iterations: 100_000 }, await crypto.subtle.importKey("raw", text.encode(pass), "PBKDF2", false, ["deriveBits"]), 256));
const same = (a, b) => { if (a.length !== b.length) return false; let d = 0; for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ b.charCodeAt(i); return d === 0; };
const clean = (s, n) => (typeof s === "string" ? s : "").replace(/[\p{C}<>]/gu, " ").replace(/\s+/g, " ").trim().slice(0, n);
const secret = (n) => b16(crypto.getRandomValues(new Uint8Array(n)));
// Without letters and numbers that look alike.
const recovery = () => [...crypto.getRandomValues(new Uint8Array(16))].map((b, i) => (i && i % 4 === 0 ? "-" : "") + "ABCDEFGHJKMNPQRSTUVWXYZ23456789"[b % 31]).join("");
const plain = (s) => String(s || "").toUpperCase().replace(/[^A-Z0-9]/g, "");
const RUDE = /n[i1]gg|f[a@]gg|r[a@4]p[i1]st|h[i1]tler|\bnaz[i1]|k[i1]ke|c[u\*]nt|\bkkk\b|p[o0]rn|p[e3]d[o0]/i;
const TAKEN = /^(admin|administrator|mod|moderator|support|official|fourthgoal|fourth_goal|legendproductions|system|staff)$/i;
const color = (c, d = "808080") => (/^[0-9a-f]{6}$/i.test(c) ? c : d), num = (n, lo, hi) => Math.min(Math.max(Math.round(Number(n)) || 0, lo), hi);

export class Board extends DurableObject {
  constructor(state, env) {
    super(state, env);
    this.sql = state.storage.sql;
    this.sql.exec(`CREATE TABLE IF NOT EXISTS users(id INTEGER PRIMARY KEY AUTOINCREMENT, user TEXT UNIQUE COLLATE NOCASE, salt TEXT, pass TEXT, code TEXT, bio TEXT DEFAULT '', color TEXT DEFAULT 'E0162B', photo TEXT DEFAULT '', fav TEXT DEFAULT '', level INTEGER DEFAULT 1, wins INTEGER DEFAULT 0, games INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0, at INTEGER);
      CREATE TABLE IF NOT EXISTS logins(token TEXT PRIMARY KEY, user INTEGER, at INTEGER);
      CREATE INDEX IF NOT EXISTS whose ON logins(user);
      CREATE TABLE IF NOT EXISTS shared(id INTEGER PRIMARY KEY AUTOINCREMENT, owner INTEGER, city TEXT, name TEXT, ab TEXT, main TEXT, second TEXT, rate INTEGER, college INTEGER, code TEXT, taken INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0, at INTEGER);
      CREATE INDEX IF NOT EXISTS fresh ON shared(college, hidden, id);
      CREATE INDEX IF NOT EXISTS best ON shared(college, hidden, taken);
      CREATE INDEX IF NOT EXISTS owned ON shared(owner);
      CREATE TABLE IF NOT EXISTS marks(what TEXT, about TEXT, who TEXT, PRIMARY KEY(what, about, who));
      CREATE TABLE IF NOT EXISTS tries(what TEXT, who TEXT, slot INTEGER, n INTEGER, PRIMARY KEY(what, who, slot));
      CREATE TABLE IF NOT EXISTS waits(room TEXT PRIMARY KEY, pool TEXT, ver TEXT, user INTEGER, rp INTEGER, since INTEGER, at INTEGER);
      CREATE TABLE IF NOT EXISTS tickets(t TEXT PRIMARY KEY, room TEXT, user INTEGER, host INTEGER, kind TEXT, at INTEGER);
      CREATE TABLE IF NOT EXISTS servers(code TEXT PRIMARY KEY, owner INTEGER, name TEXT, quarter INTEGER, at INTEGER);
      CREATE TABLE IF NOT EXISTS members(code TEXT, user INTEGER, seen INTEGER, out INTEGER DEFAULT 0, PRIMARY KEY(code, user));
      CREATE INDEX IF NOT EXISTS inside ON members(user);
      CREATE TABLE IF NOT EXISTS salt(v TEXT);`);
    const has = new Set(this.all("PRAGMA table_info(users)").map((c) => c.name));
    for (const [c, d] of [["rp", "INTEGER DEFAULT 0"], ["rwins", "INTEGER DEFAULT 0"], ["rgames", "INTEGER DEFAULT 0"], ["coins", "INTEGER DEFAULT 500"], ["gear", "TEXT DEFAULT ''"]]) if (!has.has(c)) this.sql.exec(`ALTER TABLE users ADD COLUMN ${c} ${d}`);
    this.sql.exec("CREATE INDEX IF NOT EXISTS ranked ON users(rp)");
    if (!this.all("SELECT v FROM salt").length) this.sql.exec("INSERT INTO salt VALUES(?)", crypto.randomUUID());
    this.salt = this.all("SELECT v FROM salt")[0].v;
  }
  all(q, ...a) { return this.sql.exec(q, ...a).toArray(); }
  one(q, ...a) { return this.all(q, ...a)[0]; }
  /** Counts someone once for each thing. True the first time. */
  mark(what, about, who) { return this.all("INSERT OR IGNORE INTO marks VALUES(?,?,?) RETURNING what", what, String(about), String(who)).length > 0; }
  /** True while he hasn't tried this too often in the last while. */
  may(what, who, most, span) {
    const slot = Math.floor(Date.now() / span); this.sql.exec("DELETE FROM tries WHERE what=? AND slot<?", what, slot);
    return this.one("INSERT INTO tries VALUES(?,?,?,1) ON CONFLICT DO UPDATE SET n=n+1 RETURNING n", what, String(who), slot).n <= most;
  }
  face(u, mine) { const open = mine || !u.hidden; return { user: u.user, bio: open ? u.bio : "", color: u.color, photo: open ? u.photo : "", fav: u.fav, level: u.level, wins: u.wins, games: u.games, since: u.at, rp: u.rp, rwins: u.rwins, rgames: u.rgames, ...(mine && { coins: u.coins, gear: u.gear.split(",").filter(Boolean) }) }; }
  async enter(id) {
    const token = secret(32); this.sql.exec("INSERT INTO logins VALUES(?,?,?)", await hash(token), id, Date.now());
    this.sql.exec("DELETE FROM logins WHERE user=? AND token NOT IN (SELECT token FROM logins WHERE user=? ORDER BY at DESC LIMIT 8)", id, id);
    return { token, me: this.face(this.one("SELECT * FROM users WHERE id=?", id), true) };
  }

  async fetch(q) {
    const url = new URL(q.url), [, top = "", id, act, more] = url.pathname.split("/"), how = q.method;
    if (more !== undefined) return no(404, "Nothing here.");
    const ip = (await hash(this.salt + (q.headers.get("cf-connecting-ip") || ""))).slice(0, 24);
    const token = (q.headers.get("authorization") || "").replace(/^Bearer /, ""), boss = !!this.env.ADMIN && token === this.env.ADMIN;
    const me = token && !boss ? this.one("SELECT u.* FROM logins l JOIN users u ON u.id=l.user WHERE l.token=?", await hash(token)) : undefined;
    let b = {};
    if (how === "POST" || how === "PATCH") { const t = await q.text(); if (t.length > MOST + 5000) return no(413, "That is too big. Try smaller pictures."); if (t) { try { b = JSON.parse(t); } catch { return no(400, "That didn't come through right."); } } if (!b || typeof b !== "object") return no(400, "That didn't come through right."); }
    const way = `${how} ${top}${id === undefined || id === "" ? "" : "/*"}${act === undefined ? "" : "/" + act}`;
    switch (way) {
      case "POST signup": return this.signup(b, ip);
      case "POST login": return this.login(b, ip);
      case "POST reset": return this.reset(b, ip);
      case "POST logout": if (token) this.sql.exec("DELETE FROM logins WHERE token=?", await hash(token)); return say({ ok: true });
      case "GET me": return me ? say({ me: this.face(me, true) }) : no(401, "Log in first.");
      case "PATCH me": return me ? this.change(me, b) : no(401, "Log in first.");
      case "POST me/*": if (id !== "delete") break; return me ? this.leave(me, b) : no(401, "Log in first.");
      case "POST play": return me ? this.play(me, b) : no(401, "Log in to play online.");
      case "GET ranks": return say({ people: this.all("SELECT * FROM users WHERE rgames>0 AND hidden=0 ORDER BY rp DESC, rwins DESC LIMIT 50").map((u) => ({ user: u.user, color: u.color, rp: u.rp, wins: u.rwins, games: u.rgames })) });
      case "POST buy": return me ? this.buy(me, b) : no(401, "Log in to use the shop.");
      case "GET servers": case "POST servers": case "GET servers/*": case "DELETE servers/*": case "POST servers/*/join": case "POST servers/*/leave": case "POST servers/*/kick": return me ? this.server(me, q.method, id, act, b) : no(401, "Log in to play online.");
      case "GET users/*": return this.profile(id);
      case "DELETE users/*": { if (!boss) return no(403, "Not yours."); const u = this.one("SELECT * FROM users WHERE user=?", id); if (u) this.wipe(u.id); return say({ ok: true }); }
      case "POST users/*/report": {
        if (!me) return no(401, "Log in first."); const u = this.one("SELECT * FROM users WHERE user=?", id); if (!u || u.id === me.id) return no(404, "Nobody by that name.");
        if (this.mark("user", u.id, me.id) && this.count("user", u.id) >= REPORTS) this.sql.exec("UPDATE users SET hidden=1 WHERE id=?", u.id); return say({ ok: true });
      }
      case "GET teams": return this.list(url.searchParams);
      case "POST teams": return me ? this.share(me, b) : no(401, "Log in to share a team.");
      case "GET teams/*": case "DELETE teams/*": case "POST teams/*/report": {
        const n = /^\d{1,12}$/.test(id) ? Number(id) : 0, t = this.one("SELECT * FROM shared WHERE id=?", n); if (!t || (t.hidden && how !== "DELETE")) return no(404, "That team is gone.");
        if (how === "GET") { if (this.mark("take", n, me ? me.id : ip)) this.sql.exec("UPDATE shared SET taken=taken+1 WHERE id=?", n); return say({ id: n, code: t.code }); }
        if (how === "DELETE") { if (!boss && (!me || me.id !== t.owner)) return no(403, "That isn't your team."); this.sql.exec("DELETE FROM shared WHERE id=?", n); return say({ ok: true }); }
        if (!me) return no(401, "Log in first."); if (this.mark("team", n, me.id) && this.count("team", n) >= REPORTS) this.sql.exec("UPDATE shared SET hidden=1 WHERE id=?", n); return say({ ok: true });
      }
    }
    return no(404, "Nothing here.");
  }
  /** Someone who wants a game. Strangers wait in a pool: any, ranked, or that of a private server. */
  async play(me, b) {
    const now = Date.now(), ver = clean(b.ver, 20), code = plain(b.room).slice(0, 12); this.sql.exec("DELETE FROM waits WHERE at<?", now - 25_000); this.sql.exec("DELETE FROM tickets WHERE at<?", now - 60_000);
    if (b.how === "stop") { this.sql.exec("DELETE FROM waits WHERE user=?", me.id); return say({ ok: true }); }
    const full = () => no(429, "Online games are full for today. Try again tomorrow.");
    const ticket = (room, host, kind, quarter = 180) => { const t = secret(16); this.sql.exec("INSERT INTO tickets VALUES(?,?,?,?,?,?)", t, room, me.id, host ? 1 : 0, kind, now); return say({ room, ticket: t, host, quarter }); };
    // The longer two people wait, the further apart in rank they may be.
    const find = (pool, v, since) => this.all("SELECT * FROM waits WHERE pool=? AND ver=? AND user<>? ORDER BY since LIMIT 200", pool, v, me.id).filter((w) => pool !== "ranked" || Math.abs(w.rp - me.rp) <= 150 + (now - Math.min(w.since, since)) / 60).sort((x, y) => (pool === "ranked" ? Math.abs(x.rp - me.rp) - Math.abs(y.rp - me.rp) : 0))[0];
    const meet = (w) => { if (!this.may("rooms", "all", GAMES, DAY)) return full(); this.sql.exec("DELETE FROM waits WHERE room=? OR user=?", w.room, me.id); return ticket(w.room, false, w.pool[0] === "s" ? "server" : w.pool); };
    if (b.how === "still") {
      const own = this.one("UPDATE waits SET at=? WHERE room=? AND user=? RETURNING *", now, code, me.id); if (!own) return say({ gone: true });
      const w = own.pool === "ranked" && find(own.pool, own.ver, own.since); return w ? meet(w) : say({ ok: true });
    }
    if (!this.may("play", me.id, 60, DAY)) return no(429, "That's a lot of games for one day. Come back tomorrow.");
    this.sql.exec("DELETE FROM waits WHERE user=?", me.id);
    if (b.how === "join") { if (code.length !== 5) return no(400, "Codes are 5 or 6 letters."); return this.may("rooms", "all", GAMES, DAY) ? ticket(code, false, "friend") : full(); }
    if (b.how === "friend") return ticket(plain(recovery()).slice(0, 5), true, "friend");
    const home = b.how === "server" && this.inside(me, code); if (b.how === "server" && !home) return no(404, "You aren't in that server any more.");
    if (!["any", "ranked", "server"].includes(b.how)) return no(400, "That didn't come through right.");
    const pool = home ? "s:" + home.code : b.how, w = find(pool, ver, now); if (w) return meet(w);
    const room = plain(recovery()).slice(0, 12); this.sql.exec("INSERT INTO waits VALUES(?,?,?,?,?,?,?)", room, pool, ver, me.id, me.rp, now, now); return ticket(room, true, b.how, home?.quarter);
  }
  /** A ticket is good once. Gives who holds it. */
  redeem(t, room) { const k = this.one("DELETE FROM tickets WHERE t=? AND room=? AND at>? RETURNING user, host, kind", t, room, Date.now() - 60_000), u = k && this.one("SELECT * FROM users WHERE id=?", k.user); return u ? { host: !!k.host, id: u.id, kind: k.kind, face: this.face(u) } : null; }
  /** A game is over: ranks move, and both are paid. `won` is 1, 0, or 0.5 for the first of them. Leaving early pays nothing. */
  settle(a, b, won, kind, secs, left) {
    const us = [a, b].map((id) => this.one("SELECT * FROM users WHERE id=?", id)); if (us.some((u) => !u) || a === b) return [null, null];
    const counts = kind === "ranked" && this.may("pair", [a, b].sort((x, y) => x - y).join("-"), 5, DAY);
    return us.map((u, i) => {
      const w = i ? 1 - won : won, gap = num((us[1 - i].rp - u.rp) / 20, -12, 12), step = !counts ? 0 : w === 1 ? 25 + gap : w === 0 ? -(u.rp < 400 ? 12 : 20) + gap : 3, rp = num(u.rp + step, 0, TOP);
      const pay = kind === "friend" || secs < 90 || (left && w === 0) || !this.may("paid", u.id, 25, DAY) ? 0 : (w === 1 ? 150 : w === 0 ? 60 : 90) * (kind === "ranked" ? 2 : 1);
      this.sql.exec("UPDATE users SET rp=?, rgames=rgames+?, rwins=rwins+?, coins=coins+? WHERE id=?", rp, counts ? 1 : 0, counts && w === 1 ? 1 : 0, pay, u.id); return { won: w, was: u.rp, rp, coins: pay, kind };
    });
  }
  inside(me, code) { return this.one("SELECT s.* FROM servers s JOIN members m ON m.code=s.code WHERE s.code=? AND m.user=? AND m.out=0", code, me.id); }
  /** A private server: a name, a code to get in, and whoever has it. */
  async server(me, method, code, act, b) {
    const now = Date.now(), here = now - 40_000; code = plain(code);
    if (!code && method === "GET") return say({ servers: this.all("SELECT s.code, s.name, s.quarter, u.user AS owner, (SELECT COUNT(*) FROM members x WHERE x.code=s.code AND x.out=0) AS people, (SELECT COUNT(*) FROM members x WHERE x.code=s.code AND x.out=0 AND x.seen>?) AS here FROM members m JOIN servers s ON s.code=m.code JOIN users u ON u.id=s.owner WHERE m.user=? AND m.out=0 ORDER BY s.at", here, me.id) });
    if (!code && method === "POST") {
      const name = clean(b.name, 20); if (name.length < 3) return no(400, "Give your server a name of 3 letters or more."); if (RUDE.test(name)) return no(400, "Pick another name.");
      if (this.one("SELECT COUNT(*) AS n FROM servers WHERE owner=?", me.id).n >= 3) return no(400, "You can have 3 servers. Delete one first."); if (!this.may("server", me.id, 10, DAY)) return no(429, "Too many for one day. Try again tomorrow.");
      const c = plain(recovery()).slice(0, 6); this.sql.exec("INSERT INTO servers VALUES(?,?,?,?,?)", c, me.id, name, [60, 120, 180, 300].includes(b.quarter) ? b.quarter : 180, now); this.sql.exec("INSERT INTO members VALUES(?,?,?,0)", c, me.id, now); return say({ code: c }, 201);
    }
    if (method === "POST" && act === "join") {
      if (!this.may("knock", me.id, 40, HOUR)) return no(429, "Too many tries. Wait a while."); if (!this.one("SELECT code FROM servers WHERE code=?", code)) return no(404, "No server has that code.");
      const m = this.one("SELECT * FROM members WHERE code=? AND user=?", code, me.id); if (m?.out === 1) return no(403, "The owner took you off that server.");
      if (!m && this.one("SELECT COUNT(*) AS n FROM members WHERE code=? AND out=0", code).n >= 50) return no(400, "That server is full."); this.sql.exec("INSERT INTO members VALUES(?,?,?,0) ON CONFLICT DO UPDATE SET out=0, seen=excluded.seen", code, me.id, now); return say({ code });
    }
    const s = this.inside(me, code); if (!s) return no(404, "You aren't in that server any more."); const own = s.owner === me.id;
    if (method === "GET") {
      this.sql.exec("UPDATE members SET seen=? WHERE code=? AND user=?", now, code, me.id);
      const l = this.all("SELECT u.*, m.seen AS seen, EXISTS(SELECT 1 FROM waits w WHERE w.pool=? AND w.user=u.id AND w.at>?) AS queued FROM members m JOIN users u ON u.id=m.user WHERE m.code=? AND m.out=0 ORDER BY m.seen DESC LIMIT 50", "s:" + code, now - 25_000, code);
      return say({ code, name: s.name, quarter: s.quarter, own, people: l.map((u) => ({ user: u.user, color: u.color, rp: u.rp, here: u.seen > here, queued: !!u.queued, owner: u.id === s.owner })) });
    }
    if (method === "DELETE") { if (!own) return no(403, "Only its owner can do that."); for (const t of ["members", "servers"]) this.sql.exec(`DELETE FROM ${t} WHERE code=?`, code); return say({ ok: true }); }
    if (act === "leave") { if (own) return no(400, "It's yours. Delete it instead."); this.sql.exec("DELETE FROM members WHERE code=? AND user=?", code, me.id); return say({ ok: true }); }
    if (act === "kick") { if (!own) return no(403, "Only its owner can do that."); const u = this.one("SELECT id FROM users WHERE user=?", String(b.user || "")); if (!u || u.id === me.id) return no(400, "Nobody to take off."); this.sql.exec("UPDATE members SET out=1 WHERE code=? AND user=?", code, u.id); this.sql.exec("DELETE FROM waits WHERE user=? AND pool=?", u.id, "s:" + code); return say({ ok: true }); }
    return no(404, "There is nothing here.");
  }
  buy(me, b) {
    const item = String(b.item || ""), cost = Object.hasOwn(SHOP, item) ? SHOP[item] : 0; if (!cost) return no(404, "The shop doesn't have that."); if (me.gear.split(",").includes(item)) return no(409, "You have that one.");
    if (me.coins < cost) return no(402, `You need ${cost - me.coins} more coins.`); return say({ me: this.face(this.one("UPDATE users SET coins=coins-?, gear=CASE WHEN gear='' THEN ? ELSE gear||','||? END WHERE id=? RETURNING *", cost, item, item, me.id), true) });
  }
  count(what, about) { return this.one("SELECT count(*) c FROM marks WHERE what=? AND about=?", what, String(about)).c; }

  bad(b) { return typeof b.pass !== "string" || b.pass.length < 8 ? "Use a password with 8 letters or more." : b.pass.length > 72 ? "That password is too long." : null; }
  async signup(b, ip) {
    const user = typeof b.user === "string" ? b.user.trim() : "";
    if (!/^[A-Za-z0-9_]{3,16}$/.test(user)) return no(400, "Names are 3 to 16 letters, numbers or _.");
    if (RUDE.test(user) || TAKEN.test(user)) return no(400, "Pick another name.");
    const bad = this.bad(b); if (bad) return no(400, bad);
    if (b.pass.toLowerCase() === user.toLowerCase()) return no(400, "Don't use your name as the password.");
    if (this.one("SELECT id FROM users WHERE user=?", user)) return no(409, "That name is taken.");
    if (!this.may("signup", ip, 20, DAY)) return no(429, "Too many new accounts from here today.");
    const salt = secret(16), code = recovery(), pass = await scramble(b.pass, salt), kept = await hash(plain(code));
    // Someone may have taken it while this one was being scrambled.
    const u = this.one("INSERT INTO users(user,salt,pass,code,at) VALUES(?,?,?,?,?) ON CONFLICT DO NOTHING RETURNING id", user, salt, pass, kept, Date.now()); if (!u) return no(409, "That name is taken.");
    return say({ ...(await this.enter(u.id)), code }, 201);
  }
  async login(b, ip) {
    const name = String(b.user || "").trim().slice(0, 40); if (!this.may("login", ip + name.toLowerCase(), 10, HOUR / 4) || !this.may("logins", ip, 60, HOUR)) return no(429, "Too many tries. Wait 15 minutes.");
    const u = this.one("SELECT * FROM users WHERE user=?", name), got = await scramble(String(b.pass || "").slice(0, 72), u ? u.salt : "nobody");
    if (!u || !same(got, u.pass)) return no(401, "Wrong name or password.");
    return say(await this.enter(u.id));
  }
  async reset(b, ip) {
    if (!this.may("reset", ip, 8, HOUR)) return no(429, "Too many tries. Wait an hour."); const bad = this.bad(b); if (bad) return no(400, bad);
    const u = this.one("SELECT * FROM users WHERE user=?", String(b.user || "").trim()); if (!u || !same(await hash(plain(b.code)), u.code)) return no(401, "Wrong name or recovery code.");
    const salt = secret(16), code = recovery(); this.sql.exec("UPDATE users SET salt=?, pass=?, code=? WHERE id=?", salt, await scramble(b.pass, salt), await hash(plain(code)), u.id); this.sql.exec("DELETE FROM logins WHERE user=?", u.id);
    return say({ ...(await this.enter(u.id)), code });
  }
  change(me, b) {
    if (!this.may("change", me.id, 120, HOUR)) return no(429, "Slow down a little.");
    const n = { ...me };
    if (b.bio !== undefined) { n.bio = clean(b.bio, 80); if (RUDE.test(n.bio)) return no(400, "Say something else about yourself."); }
    if (b.color !== undefined) n.color = color(b.color, me.color);
    if (b.fav !== undefined) n.fav = clean(b.fav, 40);
    if (b.photo !== undefined) { if (typeof b.photo !== "string" || b.photo.length > PHOTO || (b.photo && !/^\/9j\/[A-Za-z0-9+/=]+$/.test(b.photo))) return no(400, "That picture didn't work. Try another."); n.photo = b.photo; }
    if (b.level !== undefined) n.level = num(b.level, 1, 999); if (b.wins !== undefined) n.wins = num(b.wins, 0, 99999); if (b.games !== undefined) n.games = num(b.games, 0, 99999);
    this.sql.exec("UPDATE users SET bio=?, color=?, fav=?, photo=?, level=?, wins=?, games=? WHERE id=?", n.bio, n.color, n.fav, n.photo, n.level, n.wins, n.games, me.id);
    // Games against the computer pay a little too, ten a day.
    let pay = 0; for (let i = 0, w = n.wins - me.wins; i < Math.min(n.games - me.games, 10); i++) if (this.may("solo", me.id, 10, DAY)) pay += i < w ? 50 : 30;
    if (pay) this.sql.exec("UPDATE users SET coins=coins+? WHERE id=?", pay, me.id); n.coins += pay;
    return say({ me: this.face(n, true) });
  }
  async leave(me, b) { if (!this.may("leave", me.id, 10, HOUR)) return no(429, "Too many tries. Wait an hour."); if (!same(await scramble(String(b.pass || "").slice(0, 72), me.salt), me.pass)) return no(401, "Wrong password."); this.wipe(me.id); return say({ ok: true }); }
  wipe(id) { for (const t of ["DELETE FROM shared WHERE owner=?", "DELETE FROM logins WHERE user=?", "DELETE FROM waits WHERE user=?", "DELETE FROM tickets WHERE user=?", "DELETE FROM members WHERE user=?", "DELETE FROM members WHERE code IN (SELECT code FROM servers WHERE owner=?)", "DELETE FROM servers WHERE owner=?", "DELETE FROM users WHERE id=?"]) this.sql.exec(t, id); this.sql.exec("DELETE FROM marks WHERE who=? OR (what='user' AND about=?)", String(id), String(id)); }
  profile(name) { const u = this.one("SELECT * FROM users WHERE user=?", name); if (!u) return no(404, "Nobody by that name."); return say({ user: this.face(u), teams: this.all(`SELECT ${CARD} FROM shared s JOIN users u ON u.id=s.owner WHERE s.owner=? AND s.hidden=0 ORDER BY s.id DESC LIMIT 60`, u.id) }); }

  list(p) {
    const page = num(p.get("page"), 0, 5000), college = p.get("college") === "1" ? 1 : 0, find = "%" + clean(p.get("q"), 30).replace(/[\\%_]/g, "\\$&") + "%";
    const rows = this.all(`SELECT ${CARD} FROM shared s JOIN users u ON u.id=s.owner WHERE s.college=? AND s.hidden=0 AND (s.city || ' ' || s.name || ' ' || u.user) LIKE ? ESCAPE '\\' ORDER BY ${p.get("sort") === "top" ? "s.taken DESC, s.id DESC" : "s.id DESC"} LIMIT ? OFFSET ?`, college, find, PAGE + 1, page * PAGE);
    return say({ teams: rows.slice(0, PAGE), more: rows.length > PAGE });
  }
  share(me, b) {
    if (typeof b.code !== "string" || b.code.length > MOST || !/^FG1:[A-Za-z0-9+/=]+!$/.test(b.code)) return no(400, "That isn't a team.");
    const city = clean(b.city, 18), name = clean(b.name, 18), ab = clean(b.ab, 4);
    if (!name) return no(400, "Give your team a name first."); if (RUDE.test([city, name, ab].join(" "))) return no(400, "Pick another name for this team.");
    if (this.one("SELECT id FROM shared WHERE code=? LIMIT 1", b.code)) return no(409, "That team is already up.");
    if (this.one("SELECT count(*) c FROM shared WHERE owner=?", me.id).c >= 60) return no(429, "You have 60 teams up. Take one down first."); if (!this.may("share", me.id, 20, DAY)) return no(429, "That's enough teams for today. Come back tomorrow.");
    const { id } = this.one("INSERT INTO shared(owner,city,name,ab,main,second,rate,college,code,at) VALUES(?,?,?,?,?,?,?,?,?,?) RETURNING id", me.id, city, name, ab, color(b.main), color(b.second), num(b.rate, 40, 99), b.college ? 1 : 0, b.code, Date.now());
    return say({ id }, 201);
  }
}
const CARD = `s.id, s.city, s.name, s.ab, s.main, s.second, s.rate, s.college, s.taken, u.user AS "by"`;

/** Where two games meet. Whatever one sends goes straight to the other. Words, not bytes, are for the room itself: how it ended. */
export class Room extends DurableObject {
  constructor(state, env) { super(state, env); this.env = env; }
  async fetch(q) {
    const { face, ...who } = JSON.parse(decodeURIComponent(q.headers.get("x-who"))), [a, b] = Object.values(new WebSocketPair()), here = this.open(), foe = here[0]?.deserializeAttachment();
    const wrong = who.host ? here.length > 0 : here.length === 0 ? "Nobody is in that room." : here.length > 1 || foe.foe ? "That room is full." : foe.id === who.id ? "That's your own code. Give it to a friend." : null;
    this.ctx.acceptWebSocket(b); b.serializeAttachment({ ...who, out: !!wrong });
    if (wrong) { b.send(JSON.stringify({ no: wrong === true ? "Try again." : wrong })); b.close(1000, "no"); }
    else if (!foe) await this.ctx.storage.put("face", face); // Kept apart: a photo is too big for a socket's own notes.
    else { const first = await this.ctx.storage.get("face"); const at = Date.now(), kind = foe.kind; here[0].serializeAttachment({ ...foe, foe: who.id, at }); b.serializeAttachment({ ...who, kind, foe: foe.id, at }); here[0].send(JSON.stringify({ start: true, host: true, other: face, kind })); b.send(JSON.stringify({ start: true, host: false, other: first, kind })); }
    return new Response(null, { status: 101, webSocket: a });
  }
  open() { return this.ctx.getWebSockets().filter((w) => w.readyState === 1 && !w.deserializeAttachment()?.out); }
  async webSocketMessage(w, m) {
    const size = typeof m === "string" ? m.length : m.byteLength, now = Math.floor(Date.now() / 1000), t = (this.rate ??= new Map()), r = t.get(w) || { s: now, n: 0 }, me = w.deserializeAttachment();
    if (r.s !== now) { r.s = now; r.n = 0; } t.set(w, r); if (size > 200_000 || ++r.n > 120) return w.close(1008, "too much"); if (me?.out) return;
    const o = this.open().find((o) => o !== w); if (typeof m !== "string") return o?.send(m);
    let end; try { end = JSON.parse(m).over; } catch { return; } if (!["won", "lost", "tie"].includes(end) || me.done || me.said || !me.foe) return; w.serializeAttachment({ ...me, said: end });
    // Whoever says he lost is believed. Winning takes both.
    const his = o?.deserializeAttachment().said; if (end === "lost" && his !== "lost") return this.end(w, 0); if (end === "won" && his === "lost") return this.end(w, 1); if (end === "tie" && his === "tie") return this.end(w, 0.5);
  }
  /** Settles it once, and tells whoever is still here what it did for him. */
  async end(w, won, left = false) {
    const me = w.deserializeAttachment(); if (!me?.foe || me.done) return; const l = this.ctx.getWebSockets().filter((x) => !x.deserializeAttachment()?.out); for (const x of l) x.serializeAttachment({ ...x.deserializeAttachment(), done: true });
    const [mine, his] = await this.env.BOARD.get(this.env.BOARD.idFromName("all")).settle(me.id, me.foe, won, me.kind, (Date.now() - me.at) / 1000, left);
    for (const x of l) if (x.readyState === 1) x.send(JSON.stringify({ paid: x.deserializeAttachment().id === me.id ? mine : his }));
  }
  async webSocketClose(w) { try { w.close(1000, "bye"); } catch {} await this.gone(w); }
  async webSocketError(w) { await this.gone(w); }
  /** Walking out of a game is losing it. */
  async gone(w) { const me = w.deserializeAttachment(); if (!me || me.out || me.gone) return; w.serializeAttachment({ ...me, gone: true }); const o = this.open().filter((o) => o !== w); await this.end(w, me.said === "tie" ? 0.5 : 0, me.said !== "tie"); for (const x of o) { try { x.send(JSON.stringify({ left: true })); x.close(1000, "left"); } catch {} } if (!o.length) await this.ctx.storage.deleteAll(); }
}
