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
// Out, back in with the recovery code, and gone.
await is(200, "/logout", "POST", {}, again.token); await is(401, "/me", "GET", null, again.token);
await is(401, "/reset", "POST", { user: A, code: "AAAA-AAAA-AAAA-AAAA", pass }); const r = await is(200, "/reset", "POST", { user: A, code: a.code.toLowerCase(), pass: "another horse" }); assert.notEqual(r.code, a.code);
await is(401, "/me", "GET", null, a.token); await is(401, "/login", "POST", { user: A, pass }); await is(401, "/reset", "POST", { user: A, code: a.code, pass });
await is(401, "/me/delete", "POST", { pass: "nope nope" }, r.token); await is(200, "/me/delete", "POST", { pass: "another horse" }, r.token); await is(200, "/me/delete", "POST", { pass }, b.token); await is(404, "/users/" + A); await is(404, "/other");
console.log("all good");
