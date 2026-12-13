const { createServer } = require("node:http");
const { readFile } = require("node:fs/promises");
const { extname, join } = require("node:path");

const [, , web, sdk, port] = process.argv;
const prefix = "/play/github.com/idy/windbell-isle-gizlet/preview/";
const types = {
    ".wasm": "application/wasm", ".js": "text/javascript", ".html": "text/html; charset=utf-8",
    ".css": "text/css", ".json": "application/json", ".png": "image/png",
};
const player = `<!doctype html>
<style>body { margin:0 } iframe { display:block; width:100vw; height:100vh; border:0; pointer-events:none }</style>
<iframe sandbox="allow-scripts allow-pointer-lock" allow="autoplay" tabindex="-1"></iframe>
<script type="module">
import { connectFrame } from "/sdk/input/1.js";
const frame = document.querySelector("iframe");
const load = () => JSON.parse(localStorage.getItem("player") || "{}");
connectFrame(frame, { storage: { load, save(key, value) {
    const files = load();
    if (value === null) delete files[key];
    else files[key] = value;
    localStorage.setItem("player", JSON.stringify(files));
} } });
frame.src = "${prefix}index.html";
</script>`;

function preview(listenPort) {
    const server = createServer(async (request, response) => {
        const origin = `http://127.0.0.1:${server.address().port}`;
        try {
            const path = decodeURIComponent(new URL(request.url, origin).pathname);
            if (path === "/player") {
                response.setHeader("Content-Type", types[".html"]);
                return response.end(player);
            }
            const module = path.match(/^\/sdk\/input\/([\w-]+\.js)$/);
            const hosted = path.startsWith(prefix);
            const file = module ? (module[1] === "1.js" ? "index.js" : module[1])
                : path.slice(hosted ? prefix.length : 1) || "index.html";
            if (file.includes("\\") || file.split("/").some(part => part === "..")) throw Error();
            const body = await readFile(join(module ? sdk : web, file));
            if (hosted) {
                response.setHeader("Content-Security-Policy", [
                    "sandbox allow-scripts allow-pointer-lock",
                    `default-src ${origin} data: blob:`,
                    `script-src ${origin} blob: 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'`,
                    `style-src ${origin} 'unsafe-inline'`, "base-uri 'none'", "form-action 'none'",
                ].join("; "));
            }
            response.setHeader("Access-Control-Allow-Origin", "*");
            response.setHeader("Content-Type", types[extname(file)] || "application/octet-stream");
            response.end(body);
        } catch {
            response.writeHead(404).end();
        }
    });
    server.listen(listenPort, "127.0.0.1", () => {
        console.log(`Windbell Isle at http://127.0.0.1:${server.address().port}/ and /player`);
    });
    return server;
}

if (require.main === module) preview(Number(port || 8080));
module.exports = preview;
