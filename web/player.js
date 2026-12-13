import { guest } from "/sdk/input/1.js";
import { attachSaves } from "./saves.js";

const input = guest();
const canvas = document.querySelector("#canvas");
const status = document.querySelector("#status");
const saveStatus = document.querySelector("#save-status");
const language = navigator.language.startsWith("zh") ? "zh-CN" : "en";
let loading = true;
document.documentElement.lang = language;
document.documentElement.classList.toggle("hosted", input.hosted);
if (language === "zh-CN") status.textContent = "正在前往风铃屿…";

function showSaveStatus(problem) {
    const chinese = language === "zh-CN";
    saveStatus.hidden = !problem;
    if (problem === "restore") {
        saveStatus.textContent = chinese ? "部分存档无法读取。" : "Some saved progress could not be loaded.";
    } else if (problem === "blocked") {
        saveStatus.textContent = chinese ? "存档读取失败，已暂停保存。请刷新重试。" : "Couldn’t load save. Saving disabled. Reload to retry.";
    } else if (problem === "write") {
        saveStatus.textContent = chinese ? "进度尚未保存，正在重试…" : "Progress is unsaved. Retrying…";
    } else {
        saveStatus.textContent = "";
    }
}

function showError(error) {
    console.error(error);
    loading = false;
    status.hidden = false;
    status.textContent = language === "zh-CN" ? "加载失败，请刷新后重试。" : "Could not load Windbell Isle. Reload to try again.";
}

function bindButtons() {
    for (const button of document.querySelectorAll("[data-button]")) {
        const action = button.dataset.button;
        const keys = input.keysFor(action);
        const label = document.createElement("kbd");
        label.textContent = keys.map(code => code.replace(/^(Key|Arrow)/, ""))
            .sort((first, second) => first.length - second.length)[0];
        button.title = keys.join(" / ");
        button.append(label);
        button.addEventListener("pointerdown", event => {
            event.preventDefault();
            button.setPointerCapture(event.pointerId);
            input.press(event.pointerId, action);
            button.classList.add("held");
        });
        button.addEventListener("lostpointercapture", event => {
            input.release(event.pointerId);
            button.classList.remove("held");
        });
        button.addEventListener("click", event => {
            if (event.detail === 0) {
                input.press(button, action);
                requestAnimationFrame(() => input.release(button));
            }
        });
    }
}

function measure() {
    const { width, height } = canvas.getBoundingClientRect();
    if (!width || !height) return;
    const pixelRatio = window.devicePixelRatio || 1;
    const viewport = {
        width, height, pixelRatio, aspectRatio: width / height,
        pixelWidth: Math.round(width * pixelRatio),
        pixelHeight: Math.round(height * pixelRatio),
    };
    window.gizletViewport = viewport;
    window.dispatchEvent(new CustomEvent("gizlet:resize", { detail: viewport }));
}

async function fetchFile(path) {
    const response = await fetch(path.split("/").map(encodeURIComponent).join("/"));
    if (!response.ok) throw new Error(`HTTP ${response.status} loading ${path}`);
    return response;
}

async function loadAssets(fs) {
    const paths = await (await fetchFile("assets.json")).json();
    async function worker() {
        while (paths.length) {
            const path = paths.pop();
            const response = await fetchFile(path);
            fs.mkdirTree(`/${path.slice(0, path.lastIndexOf("/"))}`);
            fs.writeFile(`/${path}`, new Uint8Array(await response.arrayBuffer()), { canOwn: true });
        }
    }
    await Promise.all(Array.from({ length: Math.min(8, paths.length) }, worker));
}

async function start() {
    if (!input.hosted) bindButtons();
    new ResizeObserver(measure).observe(canvas);
    window.addEventListener("resize", measure);
    measure();
    await input.ready;
    const game = window.Module = {
        canvas,
        preRun() {
            game.addRunDependency("windbell-assets");
            Object.assign(game.ENV, {
                GIZLET_APP_DIR: "/", GIZLET_SAVE_DIR: "/save", GIZLET_LANG: language, GIZLET_SWAP_AB: "0",
                WIND_TOUCH: window.matchMedia("(pointer: coarse)").matches ? "1" : "0",
            });
            const saves = attachSaves(game.FS, input.hosted ? input.storage : null, showSaveStatus);
            Promise.all([saves, loadAssets(game.FS)]).then(([writable]) => {
                if (!writable) game.ENV.WIND_SAVE_READ_FAILED = "1";
                game.removeRunDependency("windbell-assets");
            }).catch(showError);
        },
        preMainLoop() {
            if (!input.active()) return false;
            const viewport = window.gizletViewport;
            if (viewport && (canvas.width !== viewport.pixelWidth || canvas.height !== viewport.pixelHeight)) {
                game._SetWindowSize(viewport.pixelWidth, viewport.pixelHeight);
            }
        },
        postMainLoop() {
            if (!loading) return;
            loading = false;
            status.hidden = true;
        },
        onAbort: showError,
    };
    const script = document.createElement("script");
    script.src = "./windbell-isle.js";
    script.onerror = showError;
    document.head.append(script);
}

window.addEventListener("unhandledrejection", event => {
    if (loading) showError(event.reason);
});
start().catch(showError);
