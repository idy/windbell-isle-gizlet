const assert = require("node:assert/strict");
const { once } = require("node:events");
const { chromium } = require("playwright");
const preview = require("./preview.cjs");
const slot = "io.github.idy.windbell-isle.save.v1";

async function observeInput(frame) {
    await frame.evaluate(async () => {
        const { TARGETS } = await import("/sdk/input/1.js");
        const poll = gizletInput.poll;
        globalThis.held = new Set();
        gizletInput.poll = () => {
            const state = poll();
            held.clear();
            for (const name of ["a", "right", "y", "start"]) {
                if (state.buttons[TARGETS.indexOf(name)]) held.add(name);
            }
            return state;
        };
    });
}

async function blockWrites(frame) {
    await frame.evaluate(slot => {
        const storage = gizletInput.hosted ? gizletInput.storage : Storage.prototype;
        const write = storage.setItem;
        storage.setItem = function (key, value) {
            if (key === slot) throw new DOMException("Storage full", "QuotaExceededError");
            return write.call(this, key, value);
        };
        globalThis.allowWrites = () => { storage.setItem = write; };
    }, slot);
}

async function readVoyage(frame) {
    return frame.evaluate(() => Module.FS.readFile("/save/voyage.json", { encoding: "utf8" }));
}

async function checkAutosave(page, frame, hosted, taught) {
    const text = await readVoyage(frame);
    const voyage = JSON.parse(text);
    assert.equal(voyage.begun, true);
    assert.equal(voyage.taught, taught);
    const entry = JSON.stringify(["/save/voyage.json", Buffer.from(text).toString("base64")]);
    await page.waitForFunction(({ hosted, slot, entry }) => {
        const saved = hosted ? JSON.parse(localStorage.getItem("player"))?.[slot] : localStorage.getItem(slot);
        return saved?.includes(entry) && !saved.includes("/save/voyage.tmp");
    }, { hosted, slot, entry });
    return text;
}

async function play(browser, origin, hosted) {
    const viewport = hosted ? { width: 640, height: 480 } : { width: 560, height: 700 };
    const page = await browser.newPage({ viewport, deviceScaleFactor: 2, locale: hosted ? "zh-CN" : "en-US" });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("console", message => {
        if (message.type() === "error") console.error(message.text());
    });
    await page.addInitScript(({ hosted, slot }) => {
        if (window !== window.top) return;
        const key = hosted ? "player" : slot;
        if (localStorage.getItem(key) !== null) return;
        const damaged = JSON.stringify([
            null, ["/save/../escaped.bin", "AQ=="], ["/save/broken.bin", "%"],
            ["/save/recovered.bin", "AP8l"],
        ]);
        localStorage.setItem(key, hosted ? JSON.stringify({ [slot]: damaged }) : "[");
    }, { hosted, slot });
    async function launch() {
        if (page.url() === "about:blank") await page.goto(hosted ? `${origin}/player` : origin);
        else await page.reload();
        const screen = hosted ? page.frameLocator("iframe") : page;
        await screen.locator("#status[hidden]").waitFor({ state: "attached", timeout: 60000 });
        const frame = hosted ? page.frames().find(item => item.parentFrame()) : page.mainFrame();
        assert.equal(await frame.evaluate(() => gizletInput.hosted), hosted);
        assert.equal(await frame.evaluate(() => origin === "null"), hosted);
        assert.equal(await frame.evaluate(() => Module.FS.cwd()), "/");
        assert.equal(await frame.evaluate(() => Module.ENV.GIZLET_SAVE_DIR), "/save");
        assert.equal(await frame.evaluate(() => Module.ENV.WIND_TOUCH), "0");
        assert.ok(await frame.evaluate(() => Module.canvas.getContext("webgl2") && !Module.canvas.getContext("webgl2").isContextLost()));
        assert.ok(await frame.evaluate(() => Module.FS.readdir("/assets").length > 2));
        await observeInput(frame);
        return frame;
    }
    let frame = await launch();
    async function press(key, button) {
        await page.keyboard.down(key);
        await frame.waitForFunction(button => held.has(button), button);
        await page.keyboard.up(key);
        await frame.waitForFunction(button => !held.has(button), button);
    }
    const warning = frame.locator("#save-status");
    assert.ok(await warning.isVisible());
    assert.match(await warning.textContent(), hosted ? /读取/ : /loaded/);
    if (hosted) {
        assert.deepEqual(await frame.evaluate(() => Array.from(Module.FS.readFile("/save/recovered.bin"))), [0, 255, 37]);
        assert.equal(await frame.evaluate(() => Module.FS.readdir("/").includes("escaped.bin")), false);
        assert.equal(await frame.evaluate(() => Module.FS.readdir("/save").includes("broken.bin")), false);
    }

    await blockWrites(frame);
    await press("Enter", "a");
    assert.match(await warning.textContent(), hosted ? /重试/ : /Retrying/);
    await frame.evaluate(() => allowWrites());
    await checkAutosave(page, frame, hosted, false);
    await warning.waitFor({ state: "hidden" });
    const recovery = await page.evaluate(({ hosted, slot }) => {
        const key = `${slot}.recovery`;
        return hosted ? JSON.parse(localStorage.getItem("player"))[key] : localStorage.getItem(key);
    }, { hosted, slot });
    if (hosted) assert.match(recovery, /broken\.bin/);
    else assert.equal(recovery, "[");

    for (let line = 0; line < 3; line++) await press("Enter", "a");
    await press("u", "y");
    assert.equal(JSON.parse(await readVoyage(frame)).taught, false);
    await press("u", "y");
    const firstWind = await checkAutosave(page, frame, hosted, true);
    await page.setViewportSize({ width: 960, height: 540 });
    await frame.waitForFunction(() => Module.canvas.width === gizletViewport.pixelWidth &&
        Module.canvas.height === gizletViewport.pixelHeight && gizletViewport.width > 610);
    await frame.evaluate(() => {
        const fs = Module.FS;
        fs.writeFile("/save/check.tmp", new Uint8Array([0, 255, 37]));
        fs.rename("/save/check.tmp", "/save/check.bin");
    });
    await page.waitForFunction(() => Object.values(localStorage).some(value => value.includes("check.bin")));
    frame = await launch();
    assert.equal(await frame.locator("#save-status").isVisible(), false);
    assert.equal(await readVoyage(frame), firstWind);
    assert.deepEqual(await frame.evaluate(() => Array.from(Module.FS.readFile("/save/check.bin"))), [0, 255, 37]);
    await frame.evaluate(() => Module.FS.unlink("/save/check.bin"));
    await page.waitForFunction(() => !Object.values(localStorage).some(value => value.includes("check.bin")));
    await press("Enter", "a");
    await press("ArrowRight", "right");
    await press("p", "start");
    await checkAutosave(page, frame, hosted, true);
    assert.deepEqual(errors, []);
    await page.close();
    console.log(`Passed ${hosted ? "sandboxed" : "standalone"} WebGL 2, input, resize, save recovery, retry, first wind and reload checks`);
}

async function checkReadFailures(browser, origin) {
    const page = await browser.newPage({ hasTouch: true, isMobile: true, locale: "en-US" });
    const progress = JSON.stringify({
        begun: true, taught: true, bridge: false, order: [2, 1], shards: 4, kite: 0, finished: false, safe: 6,
    });
    const saved = JSON.stringify([["/save/voyage.json", Buffer.from(progress).toString("base64")]]);
    await page.addInitScript(({ slot, saved }) => {
        const read = Storage.prototype.getItem;
        let failures = Number(new URLSearchParams(location.search).get("failures"));
        if (failures === 1) localStorage.setItem(slot, saved);
        Storage.prototype.getItem = function (key) {
            if (key === slot && failures-- > 0) throw new DOMException("Read unavailable", "UnknownError");
            return read.call(this, key);
        };
    }, { slot, saved });
    async function launch(failures) {
        await page.goto(`${origin}/?failures=${failures}`);
        await page.locator("#status[hidden]").waitFor({ state: "attached", timeout: 60000 });
    }
    await launch(1);
    assert.equal(await page.evaluate(() => Module.ENV.WIND_TOUCH), "1");
    assert.equal(await readVoyage(page), progress);
    assert.ok(await page.locator("#save-status").isHidden());

    await launch(2);
    assert.match(await page.locator("#save-status").innerText(), /Saving disabled/);
    assert.equal(await page.evaluate(() => Module.ENV.WIND_SAVE_READ_FAILED), "1");
    await page.locator('[data-button="a"]').tap();
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert.equal(await page.evaluate(() => Module.FS.readdir("/save").includes("voyage.json")), false);
    await page.evaluate(() => {
        Module.FS.writeFile("/save/other.bin", new Uint8Array([1]));
        window.dispatchEvent(new Event("pagehide"));
    });
    assert.equal(await page.evaluate(slot => localStorage.getItem(slot), slot), saved);
    await launch(0);
    assert.equal(await readVoyage(page), progress);
    await page.close();
    console.log("Passed touch mode, transient read retry, protected save and recovery checks");
}

async function main() {
    const server = preview(0);
    let browser;
    try {
        await once(server, "listening");
        const origin = `http://127.0.0.1:${server.address().port}`;
        browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
        await play(browser, origin, false);
        await play(browser, origin, true);
        await checkReadFailures(browser, origin);
    } finally {
        await browser?.close();
        server.close();
    }
}

main().catch(error => {
    console.error(error);
    process.exitCode = 1;
});
