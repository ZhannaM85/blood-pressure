/* Boot failure screen, copy-logs, and shell probes. Loaded after boot.js. */
(function (boot) {
  if (!boot) return;

  function buildLog() {
    var lines = [
      "Blood pressure boot log",
      "time: " + new Date().toISOString(),
      "url: " + location.href,
      "userAgent: " + navigator.userAgent,
      "language: " + (navigator.language || ""),
      "online: " + String(navigator.onLine),
      "webassembly: " + (window.WebAssembly ? "yes" : "no"),
      "version: " + boot.version,
      "timeoutFired: " + (boot.timeoutFired ? "yes" : "no"),
      "started: " + (boot.started ? "yes" : "no"),
      "elapsedMs: " + (Date.now() - boot.t0),
      "steps:",
    ];
    lines = lines.concat(boot.steps.length ? boot.steps : ["(none)"]);
    lines.push("assets:");
    lines = lines.concat(boot.assets.length ? boot.assets : ["(none)"]);
    lines.push("probes:");
    lines = lines.concat(boot.probes.length ? boot.probes : ["(none)"]);
    lines.push("errors:");
    lines = lines.concat(boot.errors.length ? boot.errors : ["(none)"]);
    lines.push("rejections:");
    lines = lines.concat(boot.rejections.length ? boot.rejections : ["(none)"]);
    var resources = [];
    if (window.performance && performance.getEntriesByType) {
      var entries = performance.getEntriesByType("resource");
      for (var i = 0; i < entries.length; i++) {
        var entry = entries[i];
        resources.push(
          Math.round(entry.duration) +
            "ms " +
            (entry.initiatorType || "") +
            " " +
            entry.name +
            " transfer=" +
            (entry.transferSize || 0)
        );
      }
    }
    lines.push("resources:");
    lines = lines.concat(resources.length ? resources : ["(none)"]);
    return lines.join("\n");
  }

  function copyText(text, onOk, onFail) {
    function fallback() {
      var area = document.createElement("textarea");
      area.value = text;
      area.setAttribute("readonly", "");
      area.style.position = "fixed";
      area.style.top = "0";
      area.style.left = "0";
      area.style.width = "1px";
      area.style.height = "1px";
      area.style.opacity = "0";
      document.body.appendChild(area);
      area.focus();
      area.select();
      area.setSelectionRange(0, text.length);
      var ok = false;
      try {
        ok = document.execCommand("copy");
      } catch (e) {
        ok = false;
      }
      document.body.removeChild(area);
      return ok;
    }
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(onOk, function () {
        if (fallback()) onOk();
        else onFail();
      });
      return;
    }
    if (fallback()) onOk();
    else onFail();
  }

  function bootNode() {
    return document.getElementById("boot");
  }

  function showFailure() {
    if (boot.started) return;
    boot.failed = true;
    var node = bootNode();
    if (!node) {
      boot.pendingFailure = true;
      return;
    }
    boot.pendingFailure = false;
    node.textContent = "";
    var message = document.createElement("p");
    message.textContent = boot.copy.stalled;
    var actions = document.createElement("div");
    actions.className = "boot-actions";
    var reload = document.createElement("button");
    reload.type = "button";
    reload.className = "boot-reload";
    reload.textContent = boot.copy.reload;
    reload.addEventListener("click", function () {
      location.reload();
    });
    var copyBtn = document.createElement("button");
    copyBtn.type = "button";
    copyBtn.className = "boot-copy";
    copyBtn.textContent = boot.copy.copyLogs;
    var logBox = document.createElement("pre");
    logBox.className = "boot-log";
    logBox.id = "boot-log";
    logBox.textContent = buildLog();
    copyBtn.addEventListener("click", function () {
      var text = buildLog();
      logBox.textContent = text;
      copyText(
        text,
        function () {
          copyBtn.textContent = boot.copy.copied;
        },
        function () {
          copyBtn.textContent = boot.copy.copyFailed;
        }
      );
    });
    actions.appendChild(reload);
    actions.appendChild(copyBtn);
    node.appendChild(message);
    node.appendChild(actions);
    node.appendChild(logBox);
  }

  function refreshLog() {
    var box = document.getElementById("boot-log");
    if (box) box.textContent = buildLog();
  }

  function probe(kind, url) {
    if (!url) return;
    var href = boot.absUrl(url);
    var startedAt = Date.now();
    boot.originalFetch(href, { cache: "no-store" })
      .then(function (response) {
        boot.probes.push(
          kind +
            " " +
            href +
            " status=" +
            response.status +
            " type=" +
            (response.headers.get("content-type") || "") +
            " ms=" +
            (Date.now() - startedAt)
        );
        refreshLog();
      })
      .catch(function (err) {
        boot.probes.push(kind + " " + href + " error=" + boot.textOf(err) + " ms=" + (Date.now() - startedAt));
        refreshLog();
      });
  }

  function probeShell() {
    var cssLinks = document.querySelectorAll("link");
    for (var i = 0; i < cssLinks.length; i++) {
      var rel = (cssLinks[i].getAttribute("rel") || "").toLowerCase();
      if (rel.indexOf("stylesheet") !== -1) probe("css", cssLinks[i].href);
      if (rel.indexOf("modulepreload") !== -1) probe("js", cssLinks[i].href);
      if (cssLinks[i].getAttribute("as") === "fetch") probe("wasm", cssLinks[i].href);
    }
    var scripts = document.querySelectorAll("script[type=module]");
    for (var s = 0; s < scripts.length; s++) {
      var text = scripts[s].textContent || "";
      var jsMatch = text.match(/from\s+['"]([^'"]+)['"]/);
      var wasmMatch = text.match(/module_or_path:\s*['"]([^'"]+)['"]/);
      if (jsMatch) probe("js", jsMatch[1]);
      if (wasmMatch) probe("wasm", wasmMatch[1]);
    }
    probe("version", "version.json");
  }

  boot.buildLog = buildLog;
  boot.showFailure = showFailure;
  boot.refreshLog = refreshLog;
  boot.probeShell = probeShell;
  if (boot.pendingFailure) showFailure();
})(window.BpBoot);
