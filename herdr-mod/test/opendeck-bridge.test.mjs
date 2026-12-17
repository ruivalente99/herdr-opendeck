import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { FALLBACK_HEROES, normalizePrefs, bridgeBaseUrl } from "../mods/opendeck-bridge/config.js";
import {
  CastResolver,
  detectAgentsModName,
  parseAgentsConfigSource,
  formatPackTitle,
} from "../mods/opendeck-bridge/cast.js";
import {
  buildSnapshot,
  paginate,
  parseContext,
  parseModel,
  sortAgents,
  agentDisplayTitle,
} from "../mods/opendeck-bridge/snapshot.js";
import { executeDeckCommand, pickUrgentAgent } from "../mods/opendeck-bridge/commands.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const MOD_DIR = path.resolve(__dirname, "../mods/opendeck-bridge");

test("all 8 built-in fallback SVG sprites exist and are valid crisp pixel-art SVGs", () => {
  assert.equal(FALLBACK_HEROES.length, 8);
  for (const hero of FALLBACK_HEROES) {
    const svgPath = path.join(MOD_DIR, "sprites", `${hero.id}.svg`);
    assert.ok(fs.existsSync(svgPath), `Missing sprite: ${svgPath}`);
    const content = fs.readFileSync(svgPath, "utf8");
    assert.match(content, /^<svg\s/);
    assert.match(content, /shape-rendering="crispEdges"/);
    assert.match(content, /<\/svg>\s*$/);
  }
});

test("normalizePrefs clamps invalid values safely", () => {
  assert.deepEqual(normalizePrefs({ port: 99999, pageSize: 0, host: "  " }), {
    host: "127.0.0.1",
    port: 47321,
    pageSize: 6,
    raiseWindow: true,
  });
  assert.equal(bridgeBaseUrl({ host: "127.0.0.1", port: 48000 }), "http://127.0.0.1:48000");
});

test("detectAgentsModName discovers themed and vanilla agents mods", () => {
  const starWarsLayout = {
    id: "root",
    children: [
      {
        id: "sidebar",
        children: [
          { id: "agents", content: { mod: "star-wars-agents" } },
        ],
      },
    ],
  };
  assert.equal(detectAgentsModName(starWarsLayout), "star-wars-agents");
  assert.equal(formatPackTitle("star-wars-agents", "star-wars"), "Star Wars");

  const unnamedBlockLayout = {
    id: "root",
    children: [{ id: "left", content: { mod: "hogwarts-agents" } }],
  };
  assert.equal(detectAgentsModName(unnamedBlockLayout), "hogwarts-agents");
});

test("parseAgentsConfigSource extracts AGENTS_CONFIG JSON cleanly", () => {
  const sample = `// Generated\nexport const AGENTS_CONFIG = {\n  "modName": "star-wars-agents",\n  "castKey": "star-wars-agents.cast",\n  "spriteDir": "mods/star-wars-agents/sprites/star-wars",\n  "cast": ["luke", "vader"],\n  "heroes": { "vader": { "name": "Darth Vader" } }\n};\n`;
  const parsed = parseAgentsConfigSource(sample);
  assert.equal(parsed.modName, "star-wars-agents");
  assert.equal(parsed.castKey, "star-wars-agents.cast");
  assert.equal(parsed.heroes.vader.name, "Darth Vader");
});

test("CastResolver uses active pack cast & caches SVG sprites, falling back cleanly", async () => {
  const files = {
    "/fake/home/mods/star-wars-agents/config.js": `export const AGENTS_CONFIG = {
      "castKey": "star-wars-agents.cast",
      "spriteDir": "mods/star-wars-agents/sprites/star-wars",
      "cast": ["luke", "yoda"],
      "heroes": {
        "vader": { "name": "Darth Vader" },
        "luke": { "name": "Luke Skywalker" }
      }
    };`,
    "/fake/home/mods/star-wars-agents/sprites/star-wars/vader.svg": `<svg viewBox="0 0 32 32"><rect width="4" height="4"/></svg>`,
  };
  const resolver = new CastResolver({
    appHome: () => "/fake/home",
    readTextFile: async (p) => files[p] ?? null,
  });

  const cfg = await resolver.ensurePackConfig("star-wars-agents");
  assert.ok(cfg);
  await resolver.ensureSprite("mods/star-wars-agents/sprites/star-wars/vader.svg");

  const vader = resolver.resolveHero({
    address: "t1",
    packConfig: cfg,
    sharedReader: (k) => (k === "star-wars-agents.cast" ? { t1: "vader" } : null),
  });
  assert.equal(vader.id, "vader");
  assert.equal(vader.name, "Darth Vader");
  assert.match(vader.svg, /^<svg/);

  const fallback = resolver.resolveHero({
    address: "t99",
    packConfig: null,
    sharedReader: () => null,
  });
  assert.ok(FALLBACK_HEROES.some((h) => h.id === fallback.id));
  assert.match(fallback.spritePath, /^mods\/opendeck-bridge\/sprites\//);
});

test("sortAgents orders pinned -> blocked -> done -> working -> idle by seq", () => {
  const list = [
    { address: "t1", status: "idle", seq: 10, pinned: false },
    { address: "t2", status: "working", seq: 20, pinned: false },
    { address: "t3", status: "blocked", seq: 5, pinned: false },
    { address: "t4", status: "done", seq: 30, pinned: false },
    { address: "t5", status: "idle", seq: 1, pinned: true },
  ];
  const sorted = sortAgents(list, [], "priority");
  assert.deepEqual(sorted.map((a) => a.address), ["t5", "t3", "t4", "t2", "t1"]);
});

test("paginate handles N pages and N agents cleanly", () => {
  const agents = Array.from({ length: 15 }, (_, i) => ({ address: `t${i + 1}` }));
  const p0 = paginate(agents, 0, 6);
  assert.equal(p0.totalPages, 3);
  assert.equal(p0.items.length, 6);
  assert.equal(p0.items[0].address, "t1");

  const p2 = paginate(agents, 2, 6);
  assert.equal(p2.page, 2);
  assert.equal(p2.items.length, 3);
  assert.equal(p2.items[2].address, "t15");

  const clamped = paginate(agents, 99, 6);
  assert.equal(clamped.page, 2);
});

test("parseContext, parseModel and agentDisplayTitle extract live metadata", () => {
  assert.equal(parseContext("footer\nctx 67% · ready"), 67);
  assert.equal(parseContext("Context left until auto-compact: 18%"), 82);
  assert.equal(parseModel("Claude Opus 4.6 with high effort"), "Opus 4.6");
  assert.equal(agentDisplayTitle({ title: "✦ Fix auth middleware", program: { name: "Claude Code", key: "claude" }, address: "t1" }), "Fix auth middleware");
  assert.equal(
    agentDisplayTitle(
      { title: "Claude Code", tab_name: "1", tab_index: 1, program: { name: "Claude Code", key: "claude" }, address: "t1" },
      { address: "t1", report: { msg: "Implement pagination" } },
    ),
    "Implement pagination",
  );
});

test("buildSnapshot produces complete v1 snapshot payload", () => {
  const snap = buildSnapshot({
    agentsList: [
      { address: "t1", pane: "p1", space: "s1", space_name: "app", tab: "tb1", tab_index: 1, tab_name: "1", title: "Claude Code", status: "blocked", focused: true, pinned: false, seq: 9, program: { name: "Claude Code", key: "claude", icon: "icons/claude.svg" } },
    ],
    terminalsList: [
      { address: "t1", report: { msg: "Fix tests" } },
    ],
    spacesList: [{ id: "s1", index: 1, name: "app", active: true, status: "blocked" }],
    focusedInfo: { terminal: "t1" },
    themeObj: { background: "#000000", blocked: "#ff0044" },
    settingsObj: { dark: true },
    layoutName: "star-wars",
    agentsModName: "star-wars-agents",
    packConfig: { mood: { blocked: "Needs backup" } },
    sortMode: "priority",
    statsByAddress: { t1: { ctx: 72, model: "Opus 4.6" } },
    workingSinceByAddress: {},
    resolveHero: () => ({ id: "vader", name: "Darth Vader", spritePath: "mods/star-wars-agents/sprites/star-wars/vader.svg", svg: "<svg/>" }),
    now: 123456,
  });

  assert.equal(snap.version, 1);
  assert.equal(snap.pack.name, "Star Wars");
  assert.equal(snap.agents.length, 1);
  assert.equal(snap.agents[0].title, "Fix tests");
  assert.equal(snap.agents[0].hero.name, "Darth Vader");
  assert.equal(snap.agents[0].mood, "Needs backup");
  assert.equal(snap.agents[0].ctx, 72);

  // Without a character pack, an agent with a provider icon omits hero sprite so the deck shows the provider logo.
  const noPackSnap = buildSnapshot({
    agentsList: [
      { address: "t1", pane: "p1", space: "s1", space_name: "app", tab: "tb1", tab_index: 1, tab_name: "API", title: "Fix tests", status: "working", focused: true, pinned: false, seq: 1, program: { name: "Claude Code", key: "claude", icon: "icons/claude.svg" } },
    ],
    spacesList: [{ id: "s1", index: 1, name: "app", active: true, status: "working" }],
    focusedInfo: { terminal: "t1" },
    themeObj: {},
    settingsObj: { dark: true },
    layoutName: "main",
    agentsModName: "agents",
    packConfig: null,
    sortMode: "priority",
    statsByAddress: {},
    workingSinceByAddress: {},
    resolveHero: () => ({ id: "pilot", name: "Star Pilot", spritePath: "mods/opendeck-bridge/sprites/pilot.svg", svg: "<svg/>" }),
    resolveIconSvg: () => "<svg><path/></svg>",
    now: 123456,
  });
  assert.equal(noPackSnap.agents[0].hero.spritePath, null);
  assert.equal(noPackSnap.agents[0].hero.svg, null);
  assert.equal(noPackSnap.agents[0].programIconSvg, "<svg><path/></svg>");
});

test("executeDeckCommand dispatches focus, urgent, approve, interrupt, pin and theme toggle", async () => {
  const calls = [];
  const env = {
    run: (name, args) => calls.push({ name, args }),
    exec: async (cmd, args) => { calls.push({ exec: cmd, args }); return { code: 0, stdout: "", stderr: "" }; },
    agents: () => [
      { address: "t1", status: "working", seq: 1, pinned: false },
      { address: "t2", status: "blocked", seq: 5, pinned: false },
    ],
    focused: () => ({ terminal: "t1" }),
    themes: () => [{ name: "light-side", light: true }, { name: "dark-side", light: false }],
    settings: () => ({ dark: true }),
    packConfig: { themes: { light: "light-side", dark: "dark-side" } },
    raiseWindowEnabled: true,
    platform: "macos",
  };

  assert.equal(pickUrgentAgent(env.agents()).address, "t2");

  await executeDeckCommand({ type: "agent.urgent" }, env);
  assert.deepEqual(calls[0], { name: "agent.focus", args: { terminal: "t2" } });
  assert.deepEqual(calls[1], { exec: "open", args: ["-a", "Herdr"] });

  calls.length = 0;
  await executeDeckCommand({ type: "agent.approve", payload: { terminal: "t2", mode: "yes" } }, env);
  assert.deepEqual(calls.map((c) => c.name), ["agent.focus", "terminal.send_key", "terminal.send_key"]);
  assert.equal(calls[1].args.keys, "y");
  assert.equal(calls[2].args.keys, "enter");

  calls.length = 0;
  await executeDeckCommand({ type: "agent.interrupt", payload: { terminal: "t2" } }, env);
  assert.deepEqual(calls[0], { name: "terminal.send_key", args: { keys: "ctrl-c", terminal: "t2" } });

  calls.length = 0;
  await executeDeckCommand({ type: "app.theme.toggle" }, env);
  assert.deepEqual(calls[0], { name: "app.theme", args: { name: "light-side" } });

  calls.length = 0;
  await executeDeckCommand({ type: "agent.delete", payload: { terminal: "t2", pane: "p2" } }, env);
  assert.deepEqual(calls[0], { name: "pane.close", args: { pane: "p2" } });

  calls.length = 0;
  await executeDeckCommand({ type: "agent.delete", payload: { terminal: "t2", pane: "p2", space: "sp1", closeSpace: true } }, env);
  assert.deepEqual(calls[0], { name: "space.close", args: { id: "sp1", confirmed: true } });

  calls.length = 0;
  await executeDeckCommand({ type: "space.close", payload: { id: "sp2" } }, env);
  assert.deepEqual(calls[0], { name: "space.close", args: { id: "sp2", confirmed: true } });

  calls.length = 0;
  await executeDeckCommand({ type: "agent.delete", payload: { terminal: "t2" } }, env);
  assert.deepEqual(calls[0], { name: "terminal.kill", args: { terminal: "t2" } });

  calls.length = 0;
  await executeDeckCommand({ type: "agent.new", payload: { space: "sp1", argv: ["agy"] } }, env);
  assert.deepEqual(calls[0], { name: "tab.new", args: { space: "sp1", argv: ["agy"] } });

  calls.length = 0;
  await executeDeckCommand({ type: "space.new", payload: { argv: ["claude"], folder: "/tmp/proj" } }, env);
  assert.deepEqual(calls[0], { name: "space.new", args: { argv: ["claude"], folder: "/tmp/proj" } });

  calls.length = 0;
  await executeDeckCommand({ type: "pane.go", payload: { direction: "right" } }, env);
  await executeDeckCommand({ type: "app.zoom_in" }, env);
  await executeDeckCommand({ type: "app.zoom_reset" }, env);
  assert.deepEqual(calls.map((c) => c.name), ["pane.go", "app.zoom_in", "app.zoom_reset"]);
});
