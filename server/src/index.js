// The community's teams: anyone can put one up, look through them and take one home.
// GET /teams?sort=new|top&q=text&page=0&college=0|1    a page of teams, without their codes
// GET /teams/ID                                        one team's code
// POST /teams {code,by,city,name,ab,main,second,rate,college}   puts one up; answers {id,key}
// DELETE /teams/ID with the header X-Key               takes one's own down
// POST /teams/ID/report                                three people, and it is hidden
import { DurableObject } from "cloudflare:workers";

const HEAD = { "content-type": "application/json", "access-control-allow-origin": "*", "access-control-allow-headers": "content-type,x-key", "access-control-allow-methods": "GET,POST,DELETE,OPTIONS" };
const say = (x, status = 200) => new Response(JSON.stringify(x), { status, headers: HEAD });
const no = (status, error) => say({ error }, status);
const PAGE = 24, MOST = 600_000, A_DAY = 20, REPORTS = 3;

export default {
  async fetch(q, env) {
    if (q.method === "OPTIONS") return new Response(null, { status: 204, headers: HEAD });
    if (new URL(q.url).pathname === "/") return say({ ok: true, game: "Fourth & Goal" });
    if (Number(q.headers.get("content-length") || 0) > MOST + 5000) return no(413, "That team is too big. Try smaller pictures.");
    return env.BOARD.get(env.BOARD.idFromName("all")).fetch(q);
  },
};

const clean = (s, n) => (typeof s === "string" ? s : "").replace(/[\p{C}<>]/gu, "").trim().slice(0, n);
const hex = async (s) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s)))].map((b) => b.toString(16).padStart(2, "0")).join("");
const RUDE = /n[i1]gg|f[a@]gg|r[a@]p[i1]st|h[i1]tler|\bnaz[i1]|k[i1]ke|c[u\*]nt|\bkkk\b/i;

export class Board extends DurableObject {
  constructor(state, env) {
    super(state, env);
    this.sql = state.storage.sql;
    this.sql.exec(`CREATE TABLE IF NOT EXISTS teams(id INTEGER PRIMARY KEY AUTOINCREMENT, city TEXT, name TEXT, ab TEXT, who TEXT, main TEXT, second TEXT, rate INTEGER, college INTEGER, code TEXT, taken INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0, key TEXT, at INTEGER);
      CREATE INDEX IF NOT EXISTS fresh ON teams(college, hidden, id);
      CREATE INDEX IF NOT EXISTS best ON teams(college, hidden, taken);
      CREATE TABLE IF NOT EXISTS marks(team INTEGER, what TEXT, who TEXT, day INTEGER, PRIMARY KEY(team, what, who));
      CREATE TABLE IF NOT EXISTS salt(v TEXT);`);
    if (!this.sql.exec("SELECT v FROM salt").toArray().length) this.sql.exec("INSERT INTO salt VALUES(?)", crypto.randomUUID());
    this.salt = this.sql.exec("SELECT v FROM salt").one().v;
  }
  /** Counts someone once for each team. Who it was is only kept as a scrambled number. */
  mark(team, what, who) { return this.sql.exec("INSERT OR IGNORE INTO marks VALUES(?,?,?,?)", team, what, who, Math.floor(Date.now() / 864e5)).rowsWritten > 0; }

  async fetch(q) {
    const url = new URL(q.url), [, top, id, act, more] = url.pathname.split("/");
    if (top !== "teams" || more !== undefined) return no(404, "Nothing here.");
    const who = (await hex(this.salt + (q.headers.get("cf-connecting-ip") || ""))).slice(0, 24);
    if (id === undefined || id === "") {
      if (q.method === "GET") return this.list(url.searchParams);
      if (q.method === "POST") return this.add(q, who);
      return no(405, "Not that way.");
    }
    if (!/^\d{1,12}$/.test(id)) return no(404, "That team is gone.");
    const n = Number(id), t = this.sql.exec("SELECT * FROM teams WHERE id=?", n).toArray()[0];
    if (!t || (t.hidden && q.method !== "DELETE")) return no(404, "That team is gone.");
    if (act === "report" && q.method === "POST") {
      if (this.mark(n, "report", who) && this.sql.exec("SELECT count(*) c FROM marks WHERE team=? AND what='report'", n).one().c >= REPORTS) this.sql.exec("UPDATE teams SET hidden=1 WHERE id=?", n);
      return say({ ok: true });
    }
    if (act !== undefined) return no(404, "Nothing here.");
    if (q.method === "GET") {
      if (this.mark(n, "take", who)) this.sql.exec("UPDATE teams SET taken=taken+1 WHERE id=?", n);
      return say({ id: n, code: t.code });
    }
    if (q.method === "DELETE") {
      const key = q.headers.get("x-key") || "", boss = this.env.ADMIN && key === this.env.ADMIN;
      if (!boss && (await hex(key)) !== t.key) return no(403, "That isn't your team.");
      this.sql.exec("DELETE FROM teams WHERE id=?", n); this.sql.exec("DELETE FROM marks WHERE team=? AND what<>'add'", n);
      return say({ ok: true });
    }
    return no(405, "Not that way.");
  }

  list(p) {
    const page = Math.min(Math.max(parseInt(p.get("page")) || 0, 0), 5000), college = p.get("college") === "1" ? 1 : 0;
    const find = "%" + clean(p.get("q"), 30).replace(/[\\%_]/g, "\\$&") + "%";
    const rows = this.sql.exec(`SELECT id, city, name, ab, who AS "by", main, second, rate, taken FROM teams WHERE college=? AND hidden=0 AND (city || ' ' || name || ' ' || who) LIKE ? ESCAPE '\\' ORDER BY ${p.get("sort") === "top" ? "taken DESC, id DESC" : "id DESC"} LIMIT ? OFFSET ?`, college, find, PAGE + 1, page * PAGE).toArray();
    return say({ teams: rows.slice(0, PAGE), more: rows.length > PAGE });
  }

  async add(q, who) {
    const text = await q.text();
    if (text.length > MOST + 5000) return no(413, "That team is too big. Try smaller pictures.");
    let b; try { b = JSON.parse(text); } catch { return no(400, "That didn't come through right."); }
    if (!b || typeof b.code !== "string" || b.code.length > MOST || !/^FG1:[A-Za-z0-9+/=]+!$/.test(b.code)) return no(400, "That isn't a team.");
    const city = clean(b.city, 18), name = clean(b.name, 18), by = clean(b.by, 16) || "Someone", ab = clean(b.ab, 4);
    if (!name) return no(400, "Give your team a name first.");
    if (RUDE.test([city, name, by, ab].join(" "))) return no(400, "Pick another name for this one.");
    const color = (c) => (/^[0-9a-f]{6}$/i.test(c) ? c : "808080"), day = Math.floor(Date.now() / 864e5);
    if (this.sql.exec("SELECT count(*) c FROM marks WHERE what='add' AND who=? AND day=?", who, day).one().c >= A_DAY) return no(429, "That's enough teams for today. Come back tomorrow.");
    if (this.sql.exec("SELECT id FROM teams WHERE code=? LIMIT 1", b.code).toArray().length) return no(409, "That team is already up.");
    const key = crypto.randomUUID(), hash = await hex(key);
    const { id } = this.sql.exec("INSERT INTO teams(city,name,ab,who,main,second,rate,college,code,key,at) VALUES(?,?,?,?,?,?,?,?,?,?,?) RETURNING id", city, name, ab, by, color(b.main), color(b.second), Math.min(Math.max(Math.round(Number(b.rate)) || 60, 40), 99), b.college ? 1 : 0, b.code, hash, Date.now()).one();
    this.mark(id, "add", who);
    return say({ id, key }, 201);
  }
}
