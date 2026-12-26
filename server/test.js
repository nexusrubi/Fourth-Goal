// Tries out everything the server does: node test.js [address]. Start it first with `npx wrangler dev`. It cleans up after itself.
import assert from "node:assert";
const at = process.argv[2] || "http://localhost:8787";
const go = async (path, method = "GET", body, token) => { const r = await fetch(at + path, { method, headers: { "content-type": "application/json", ...(token && { authorization: "Bearer " + token }) }, body: body && JSON.stringify(body) }); return [r.status, await r.json()]; };
const is = async (want, ...a) => { const [s, j] = await go(...a); assert.equal(s, want, `${a[1] || "GET"} ${a[0]}: ${s} ${JSON.stringify(j).slice(0, 200)}`); return j; };
const tag = "t" + Math.random().toString(36).slice(2, 8), A = tag + "_a", B = tag + "_b", pass = "correct horse";
assert.equal((await is(200, "/")).accounts, true);
// Accounts.
await is(400, "/signup", "POST", { user: "a b", pass }); await is(400, "/signup", "POST", { user: A, pass: "short" }); await is(400, "/signup", "POST", { user: "admin", pass });
const a = await is(201, "/signup", "POST", { user: A, pass }), b = await is(201, "/signup", "POST", { user: B, pass });
assert.match(a.code, /^(\w{4}-){3}\w{4}$/); await is(409, "/signup", "POST", { user: A.toUpperCase(), pass });
await is(401, "/login", "POST", { user: A, pass: "wrong horse" }); await is(401, "/login", "POST", { user: tag + "zz", pass });
const again = await is(200, "/login", "POST", { user: A.toUpperCase(), pass }); assert.equal(again.me.user, A);
await is(401, "/me"); await is(401, "/me", "GET", null, "junk"); assert.equal((await is(200, "/me", "GET", null, a.token)).me.user, A);
// Profile.
const photo = "/9j/" + "A".repeat(400);
await is(400, "/me", "PATCH", { photo: "<svg>" }, a.token); await is(400, "/me", "PATCH", { photo: "/9j/" + "A".repeat(70000) }, a.token);
let me = (await is(200, "/me", "PATCH", { bio: "  Ball   is\nlife <b>", color: "123456", photo, wins: 7, level: 5000, fav: "Lions" }, a.token)).me; assert.deepEqual([me.bio, me.color, me.wins, me.level], ["Ball is life b", "123456", 7, 999]);
me = (await is(200, "/me", "PATCH", { bio: "x" }, a.token)).me; assert.equal(me.photo, photo);
const seen = await is(200, "/users/" + A); assert.equal(seen.user.photo, photo); assert.ok(!JSON.stringify(seen).match(/pass|salt|token|code/));
// Teams.
const team = (k, x = {}) => ({ code: `FG1:${btoa(tag + k)}!`, city: "Test City", name: "Kings " + tag, ab: "TC", main: "aa0000", second: "ffffff", rate: 81, ...x });
await is(401, "/teams", "POST", team(1)); const t = await is(201, "/teams", "POST", team(1), a.token); await is(409, "/teams", "POST", team(1), b.token);
await is(400, "/teams", "POST", team(2, { code: "hello" }), a.token); await is(400, "/teams", "POST", team(2, { name: "" }), a.token); await is(413, "/teams", "POST", team(2, { code: "FG1:" + "A".repeat(700000) + "!" }), a.token);
let l = await is(200, "/teams?q=" + tag); assert.equal(l.teams.length, 1); assert.equal(l.teams[0].by, A); assert.ok(!("code" in l.teams[0]));
assert.equal((await is(200, "/teams?college=1&q=" + tag)).teams.length, 0); assert.equal((await is(200, "/teams?q=%25")).teams.length, 0); assert.equal((await is(200, "/teams?q=' OR 1=1 --")).teams.length, 0);
assert.equal((await is(200, "/teams/" + t.id, "GET", null, b.token)).code, team(1).code); await is(200, "/teams/" + t.id, "GET", null, b.token); assert.equal((await is(200, "/teams?sort=top&q=" + tag)).teams[0].taken, 1);
await is(403, "/teams/" + t.id, "DELETE", null, b.token); for (let i = 0; i < 4; i++) await is(200, `/teams/${t.id}/report`, "POST", {}, b.token); await is(200, "/teams/" + t.id);
assert.equal((await is(200, "/users/" + A)).teams.length, 1); await is(200, "/teams/" + t.id, "DELETE", null, a.token); await is(404, "/teams/" + t.id);
// Playing someone: strangers with the same version, friends with a code, and nobody else in the room.
const sit = (room, t) => new Promise((ok) => { const w = new WebSocket(at.replace("http", "ws") + `/room/${room}?t=${t}`), got = []; let wake; w.binaryType = "arraybuffer"; w.next = () => new Promise((f, bad) => { const late = setTimeout(() => bad(new Error("nothing came")), 8000); const look = () => { if (got.length) { clearTimeout(late); f(got.shift()); } else wake = look; }; look(); }); w.onmessage = (e) => { got.push(typeof e.data === "string" ? JSON.parse(e.data) : new Uint8Array(e.data)); const k = wake; wake = null; k?.(); }; w.onopen = () => ok(w); w.onerror = () => ok(null); });
const left = async (w) => { for (let i = 0; i < 3; i++) if ((await w.next()).left) return true; };
const play = (how, token, x = {}) => is(200, "/play", "POST", { how, ver: tag, ...x }, token);
await is(401, "/play", "POST", { how: "any" }); await is(400, "/play", "POST", { how: "join", room: "A" }, a.token); await is(400, "/play", "POST", { how: "what" }, a.token);
const p1 = await play("any", a.token), other = await play("any", b.token, { ver: tag + "x" }), p2 = await play("any", b.token); assert.ok(p1.host && other.host && !p2.host); assert.equal(p1.room, p2.room); assert.notEqual(p1.room, other.room);
const w1 = await sit(p1.room, p1.ticket), w2 = await sit(p2.room, p2.ticket); let m1 = await w1.next(), m2 = await w2.next(); assert.ok(m1.start && m1.host && m2.start && !m2.host); assert.equal(m1.other.user, B); assert.equal(m2.other.user, A); assert.ok(!JSON.stringify([m1, m2]).match(/"(pass|salt|token|code)"/));
assert.equal(await sit(p1.room, p1.ticket), null, "a ticket works once"); assert.equal(await sit(p1.room, "junk"), null);
w1.send(new Uint8Array([1, 2, 3])); assert.deepEqual([...(await w2.next())], [1, 2, 3]); w2.send(new Uint8Array([9])); assert.deepEqual([...(await w1.next())], [9]);
w2.close(); assert.ok(await left(w1));
const f1 = await play("friend", a.token); assert.equal(f1.room.length, 5); const h1 = await sit(f1.room, f1.ticket), g1 = await play("join", b.token, { room: f1.room.toLowerCase() }), h2 = await sit(g1.room, g1.ticket); assert.ok((await h1.next()).start && (await h2.next()).start);
const g2 = await play("join", b.token, { room: f1.room }), h3 = await sit(g2.room, g2.ticket); assert.match((await h3.next()).no, /full/); const g3 = await play("join", b.token, { room: "ZZZZZ" }), h4 = await sit(g3.room, g3.ticket); assert.match((await h4.next()).no, /Nobody/); h1.close(); assert.ok(await left(h2));
const s1 = await play("any", a.token); await play("still", a.token, { room: s1.room }); await play("stop", a.token); const s2 = await play("any", b.token); assert.ok(s2.host); await play("stop", b.token);
// Ranked, coins and the shop.
const big = "/9j/" + "A".repeat(30000); await is(200, "/me", "PATCH", { photo: big }, a.token);
const who = async (t) => (await is(200, "/me", "GET", null, t)).me, meet = async (how, x) => { const p = await play(how, a.token, x), w = await sit(p.room, p.ticket), q = await play(how, b.token, x), v = await sit(q.room, q.ticket); const m = await w.next(), n = await v.next(); assert.ok(m.start && n.start); return [w, v, n, p]; };
assert.deepEqual([(await who(a.token)).rp, (await who(a.token)).coins, (await who(a.token)).gear], [0, 500, []]);
let [x1, x2, st] = await meet("ranked"); assert.equal(st.kind, "ranked"); assert.equal(st.other.photo, big); x1.send(JSON.stringify({ over: "won" })); x2.send(JSON.stringify({ over: "lost" })); const y1 = (await x1.next()).paid, y2 = (await x2.next()).paid; assert.deepEqual([y1.was, y1.rp, y2.rp, y1.coins], [0, 25, 0, 0]); x2.close(); x1.close();
[x1, x2] = await meet("ranked"); x1.close(); const g5 = [await x2.next(), await x2.next()]; assert.ok(g5.some((m) => m.left) && g5.some((m) => m.paid?.rp > 25)); assert.ok((await who(a.token)).rp < 25);
[x1, x2] = await meet("ranked"); x1.send(JSON.stringify({ over: "won" })); x2.send(JSON.stringify({ over: "won" })); const before = [(await who(a.token)).rp, (await who(b.token)).rp]; assert.deepEqual([(await who(a.token)).rp, (await who(b.token)).rp], before); x1.close(); await left(x2); x2.close();
const [f2, f3] = await meet("any"); f3.send(JSON.stringify({ over: "lost" })); assert.equal((await f2.next()).paid.rp, (await who(a.token)).rp); f2.close(); f3.close();
assert.ok((await is(200, "/ranks")).people.some((p) => p.user === B)); await is(401, "/buy", "POST", { item: "mouth:14" }); await is(404, "/buy", "POST", { item: "toString" }, a.token); await is(402, "/buy", "POST", { item: "mouth:13" }, a.token); const got = (await is(200, "/buy", "POST", { item: "mouth:14" }, a.token)).me; assert.deepEqual([got.coins, got.gear], [0, ["mouth:14"]]); await is(409, "/buy", "POST", { item: "mouth:14" }, a.token);
assert.ok(!("coins" in (await is(200, "/users/" + A)).user));
assert.equal((await is(200, "/me", "PATCH", { games: 2, wins: 8 }, a.token)).me.coins, 80); assert.equal((await is(200, "/me", "PATCH", { games: 9000 }, a.token)).me.coins, 320); assert.equal((await is(200, "/me", "PATCH", { games: 9999 }, a.token)).me.coins, 320);
// Private servers.
await is(401, "/servers"); await is(400, "/servers", "POST", { name: "x" }, a.token); const sv = await is(201, "/servers", "POST", { name: "The Yard", quarter: 60 }, a.token); assert.equal(sv.code.length, 6);
await is(404, "/play", "POST", { how: "server", room: sv.code, ver: tag }, b.token); await is(404, "/servers/" + sv.code, "GET", null, b.token); await is(404, "/servers/ABCDEF/join", "POST", {}, b.token); await is(200, `/servers/${sv.code.toLowerCase()}/join`, "POST", {}, b.token);
assert.equal((await is(200, "/servers", "GET", null, b.token)).servers[0].people, 2); const inn = await is(200, "/servers/" + sv.code, "GET", null, b.token); assert.deepEqual([inn.name, inn.own, inn.quarter, inn.people.length], ["The Yard", false, 60, 2]);
const [z1, z2, , zp] = await meet("server", { room: sv.code }); assert.equal(zp.quarter, 60); z1.close(); await left(z2); z2.close(); const out = await play("any", b.token), wt = await play("server", a.token, { room: sv.code }); assert.ok(out.host && wt.host); await play("stop", a.token); await play("stop", b.token);
await is(403, "/servers/" + sv.code, "DELETE", null, b.token); await is(403, `/servers/${sv.code}/kick`, "POST", { user: A }, b.token); await is(200, `/servers/${sv.code}/kick`, "POST", { user: B }, a.token); await is(403, `/servers/${sv.code}/join`, "POST", {}, b.token); await is(200, "/servers/" + sv.code, "DELETE", null, a.token); assert.equal((await is(200, "/servers", "GET", null, a.token)).servers.length, 0);
// Out, back in with the recovery code, and gone.
await is(200, "/logout", "POST", {}, again.token); await is(401, "/me", "GET", null, again.token);
await is(401, "/reset", "POST", { user: A, code: "AAAA-AAAA-AAAA-AAAA", pass }); const r = await is(200, "/reset", "POST", { user: A, code: a.code.toLowerCase(), pass: "another horse" }); assert.notEqual(r.code, a.code);
await is(401, "/me", "GET", null, a.token); await is(401, "/login", "POST", { user: A, pass }); await is(401, "/reset", "POST", { user: A, code: a.code, pass });
await is(401, "/me/delete", "POST", { pass: "nope nope" }, r.token); await is(200, "/me/delete", "POST", { pass: "another horse" }, r.token); await is(200, "/me/delete", "POST", { pass }, b.token); await is(404, "/users/" + A); await is(404, "/other");
console.log("all good");
