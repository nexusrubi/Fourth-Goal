// Tries out everything the server does: node test.js [address]. Start it first with `npx wrangler dev`.
import assert from "node:assert";
const at = process.argv[2] || "http://localhost:8787";
const go = async (path, method = "GET", body, headers = {}) => { const r = await fetch(at + path, { method, headers: { "content-type": "application/json", ...headers }, body: body && JSON.stringify(body) }); return [r.status, await r.json()]; };
const ip = (n) => ({ "cf-connecting-ip": "10.0.0." + n });
const tag = Math.random().toString(36).slice(2, 8), team = (k, x = {}) => ({ code: `FG1:${btoa(tag + k)}!`, by: "Tester", city: "Test City", name: "Kings " + tag, ab: "TC", main: "aa0000", second: "ffffff", rate: 81, college: false, ...x });
assert.equal((await go("/"))[1].ok, true);
let [s, a] = await go("/teams", "POST", team(1)); assert.equal(s, 201); assert.ok(a.key);
assert.equal((await go("/teams", "POST", team(1)))[0], 409);
assert.equal((await go("/teams", "POST", team(2, { code: "hello" })))[0], 400);
assert.equal((await go("/teams", "POST", team(2, { name: "" })))[0], 400);
assert.equal((await go("/teams", "POST", team(2, { code: "FG1:" + "A".repeat(700000) + "!" })))[0], 413);
let [, l] = await go("/teams?q=" + tag); assert.equal(l.teams.length, 1); assert.equal(l.teams[0].rate, 81); assert.ok(!("code" in l.teams[0]) && !("key" in l.teams[0]));
assert.equal((await go("/teams?college=1&q=" + tag))[1].teams.length, 0);
assert.equal((await go("/teams?q=%25"))[1].teams.length, 0);
assert.equal((await go("/teams?q=' OR 1=1 --"))[1].teams.length, 0);
assert.equal((await go("/teams/" + a.id))[1].code, team(1).code); await go("/teams/" + a.id);
assert.equal((await go("/teams?sort=top&q=" + tag))[1].teams[0].taken, 1);
for (let k = 10; k < 36; k++) await go("/teams", "POST", team(k), ip(k)); // From other people where the server believes it.
[, l] = await go("/teams?q=" + tag); console.log("a page of", l.teams.length, "more", l.more);
assert.equal((await go("/teams/" + a.id, "DELETE", null, { "x-key": "nope" }))[0], 403);
assert.equal((await go("/teams/" + a.id + "/report", "POST"))[0], 200); await go("/teams/" + a.id + "/report", "POST"); await go("/teams/" + a.id + "/report", "POST");
assert.equal((await go("/teams/" + a.id))[0], 200, "one person can't hide a team alone");
assert.equal((await go("/teams/" + a.id, "DELETE", null, { "x-key": a.key }))[0], 200);
assert.equal((await go("/teams/" + a.id))[0], 404); assert.equal((await go("/other"))[0], 404);
console.log("all good");
