// Fourth & Goal online: accounts, profiles, and the teams people share.
// No email is asked for. Passwords and login tokens are only kept scrambled; a recovery code gets someone back in.
//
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
const PAGE = 24, MOST = 600_000, PHOTO = 60_000, REPORTS = 3, HOUR = 36e5, DAY = 864e5;

export default {
  async fetch(q, env) {
    if (q.method === "OPTIONS") return new Response(null, { status: 204, headers: HEAD });
    if (new URL(q.url).pathname === "/") return say({ ok: true, game: "Fourth & Goal", accounts: true });
    if (Number(q.headers.get("content-length") || 0) > MOST + 5000) return no(413, "That is too big. Try smaller pictures.");
    try { return await env.BOARD.get(env.BOARD.idFromName("all")).fetch(q); } catch (e) { console.error(e); return no(500, "Something went wrong. Try again."); }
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
      CREATE TABLE IF NOT EXISTS salt(v TEXT);`);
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
  face(u, mine) { const open = mine || !u.hidden; return { user: u.user, bio: open ? u.bio : "", color: u.color, photo: open ? u.photo : "", fav: u.fav, level: u.level, wins: u.wins, games: u.games, since: u.at }; }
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
    return say({ me: this.face(n, true) });
  }
  async leave(me, b) { if (!this.may("leave", me.id, 10, HOUR)) return no(429, "Too many tries. Wait an hour."); if (!same(await scramble(String(b.pass || "").slice(0, 72), me.salt), me.pass)) return no(401, "Wrong password."); this.wipe(me.id); return say({ ok: true }); }
  wipe(id) { for (const t of ["DELETE FROM shared WHERE owner=?", "DELETE FROM logins WHERE user=?", "DELETE FROM users WHERE id=?"]) this.sql.exec(t, id); this.sql.exec("DELETE FROM marks WHERE who=? OR (what='user' AND about=?)", String(id), String(id)); }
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
