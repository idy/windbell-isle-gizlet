const slot = "io.github.idy.windbell-isle.save.v1";
const root = "/save";

function encode(bytes) {
    let text = "";
    for (let offset = 0; offset < bytes.length; offset += 8192) {
        text += String.fromCharCode(...bytes.subarray(offset, offset + 8192));
    }
    return btoa(text);
}

function restore(fs, saved) {
    if (saved === null) return true;
    let files;
    try {
        files = JSON.parse(saved);
    } catch {
        return false;
    }
    if (!Array.isArray(files)) return false;
    const restored = new Set();
    for (const entry of files) {
        if (!Array.isArray(entry) || entry.length !== 2) continue;
        const [file, content] = entry;
        if (typeof file !== "string" || typeof content !== "string" || restored.has(file)) continue;
        if (!file.startsWith(`${root}/`) || file.includes("\0") || file.includes("\\")) continue;
        const parts = file.slice(root.length + 1).split("/");
        if (parts.some(part => !part || part === ".." || part === ".")) continue;
        let data;
        try {
            data = atob(content);
        } catch (error) {
            if (file === `${root}/voyage.json`) throw error;
            continue;
        }
        fs.mkdirTree(file.slice(0, file.lastIndexOf("/")));
        fs.writeFile(file, Uint8Array.from(data, char => char.charCodeAt(0)));
        restored.add(file);
    }
    return restored.size === files.length;
}

async function readSlot(hostStorage) {
    const read = () => (hostStorage ?? window.localStorage).getItem(slot);
    try {
        return read();
    } catch {
        await new Promise(resolve => setTimeout(resolve, 100));
        return read();
    }
}

export async function attachSaves(fs, hostStorage, report = () => {}) {
    fs.mkdirTree(root);
    let damaged = null;
    try {
        const saved = await readSlot(hostStorage);
        if (!restore(fs, saved)) {
            damaged = saved;
            report("restore");
        }
    } catch {
        report("blocked");
        return false;
    }

    function collect(directory, files) {
        for (const name of fs.readdir(directory)) {
            if (name === "." || name === "..") continue;
            const file = `${directory}/${name}`;
            const { mode } = fs.lstat(file);
            if (fs.isDir(mode)) collect(file, files);
            if (fs.isFile(mode)) files.push([file, encode(fs.readFile(file))]);
        }
    }

    let queued = false;
    let retryTimer;
    let retryDelay = 1000;
    function flush() {
        if (!queued && retryTimer === undefined) return;
        queued = false;
        clearTimeout(retryTimer);
        retryTimer = undefined;
        try {
            const storage = hostStorage ?? window.localStorage;
            const files = [];
            collect(root, files);
            if (damaged !== null) {
                storage.setItem(`${slot}.recovery`, damaged);
                damaged = null;
            }
            if (files.length) storage.setItem(slot, JSON.stringify(files));
            else storage.removeItem(slot);
        } catch {
            retryTimer = setTimeout(flush, retryDelay);
            retryDelay = Math.min(retryDelay * 2, 30000);
            report("write");
            return;
        }
        retryDelay = 1000;
        report(null);
    }
    function dirty(file) {
        if (queued || !file.startsWith(`${root}/`)) return;
        queued = true;
        queueMicrotask(flush);
    }
    Object.assign(fs.trackingDelegate, {
        onOpenFile(file, flags) {
            if (flags & 3) dirty(file);
        },
        onWriteToFile: dirty,
        onDeletePath: dirty,
        onMovePath(from, to) {
            dirty(from);
            dirty(to);
        },
    });
    window.addEventListener("pagehide", flush);
    return true;
}
