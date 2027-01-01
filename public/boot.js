/* Inline-equivalent boot: diagnostics, WASM bytes load, timeout, service worker. */
(function () {
  var t0 = Date.now();
  var russian = (navigator.language || "").toLowerCase().indexOf("ru") === 0;
  var copy = russian
    ? {
        title: "Давление",
        stalled: "Приложение не запустилось. Проверьте соединение и нажмите «Обновить».",
        reload: "Обновить",
        copyLogs: "Скопировать журнал",
        copied: "Скопировано",
        copyFailed: "Не удалось скопировать",
      }
    : {
        title: "Blood pressure",
        stalled: "This page did not start. Check the connection and tap Reload.",
        reload: "Reload",
        copyLogs: "Copy logs",
        copied: "Copied",
        copyFailed: "Could not copy",
      };

  var boot = {
    t0: t0,
    started: false,
    failed: false,
    timeoutFired: false,
    pendingFailure: false,
    version: "unknown",
    steps: [],
    errors: [],
    rejections: [],
    assets: [],
    probes: [],
    copy: copy,
    originalFetch: window.fetch.bind(window),
    showFailure: function () {},
    refreshLog: function () {},
    probeShell: function () {},
  };
  window.BpBoot = boot;

  function stamp() {
    return "+" + (Date.now() - t0) + "ms";
  }
  function step(name) {
    boot.steps.push(stamp() + " " + name);
  }
  function textOf(value) {
    if (value == null) return "";
    if (typeof value === "string") return value;
    if (value && value.message) return String(value.message);
    try {
      return String(value);
    } catch (e) {
      return "unprintable";
    }
  }
  function addError(line) {
    boot.errors.push(stamp() + " " + line);
  }
  function absUrl(url) {
    try {
      return new URL(url, location.href).href;
    } catch (e) {
      return url;
    }
  }
  boot.textOf = textOf;
  boot.absUrl = absUrl;
  boot.step = step;
  boot.addError = addError;

  step("boot-script");
  document.documentElement.lang = russian ? "ru" : "en";
  document.title = copy.title;

  var wasmBytesPromise = null;

  function isWasmUrl(url) {
    return /_bg\.(?:wasm|bin)(?:[?#]|$)/i.test(url || "");
  }
  function isWasmMagic(bytes) {
    var view = new Uint8Array(bytes);
    return view.length >= 4 && view[0] === 0x00 && view[1] === 0x61 && view[2] === 0x73 && view[3] === 0x6d;
  }
  function fetchWithTimeout(url, ms) {
    var controller = window.AbortController ? new AbortController() : null;
    var init = { cache: "default", credentials: "same-origin" };
    if (controller) init.signal = controller.signal;
    var pending = boot.originalFetch(url, init);
    if (!controller) return pending;
    return new Promise(function (resolve, reject) {
      var timer = window.setTimeout(function () {
        controller.abort();
        reject(new Error("timeout " + url));
      }, ms);
      pending.then(
        function (response) {
          window.clearTimeout(timer);
          resolve(response);
        },
        function (err) {
          window.clearTimeout(timer);
          reject(err);
        }
      );
    });
  }
  function fetchWithTimeoutBody(response, url, ms) {
    return new Promise(function (resolve, reject) {
      var timer = window.setTimeout(function () {
        reject(new Error("body timeout " + url));
      }, ms);
      response.arrayBuffer().then(
        function (bytes) {
          window.clearTimeout(timer);
          resolve(bytes);
        },
        function (err) {
          window.clearTimeout(timer);
          reject(err);
        }
      );
    });
  }
  function wasmCandidates(url) {
    var href = absUrl(url);
    var list = [href];
    if (/\.wasm(?:[?#]|$)/i.test(href)) list.push(href.replace(/\.wasm(?=[?#]|$)/i, ".bin"));
    return list;
  }
  function loadWasmBytes(url) {
    if (wasmBytesPromise) return wasmBytesPromise;
    wasmBytesPromise = new Promise(function (resolve, reject) {
      var candidates = wasmCandidates(url);
      var lastError = null;
      function tryCandidate(attempt, index) {
        if (attempt >= 3) {
          wasmBytesPromise = null;
          reject(lastError || new Error("wasm unavailable"));
          return;
        }
        if (index >= candidates.length) {
          tryCandidate(attempt + 1, 0);
          return;
        }
        var candidate = candidates[index];
        step("wasm-fetch " + candidate + " #" + (attempt + 1));
        fetchWithTimeout(candidate, 8000)
          .then(function (response) {
            step(
              "wasm-status " +
                response.status +
                " " +
                (response.headers.get("content-type") || "") +
                " " +
                candidate
            );
            if (!response.ok) throw new Error("status " + response.status);
            return fetchWithTimeoutBody(response, candidate, 8000);
          })
          .then(function (bytes) {
            if (!isWasmMagic(bytes)) throw new Error("not wasm " + bytes.byteLength);
            step("wasm-bytes " + bytes.byteLength);
            resolve(bytes);
          })
          .catch(function (err) {
            lastError = err;
            addError("wasm-fetch " + candidate + " " + textOf(err));
            tryCandidate(attempt, index + 1);
          });
      }
      tryCandidate(0, 0);
    });
    return wasmBytesPromise;
  }
  window.fetch = function (input, init) {
    var url = "";
    if (typeof input === "string") url = input;
    else if (input && typeof input.url === "string") url = input.url;
    if (isWasmUrl(url)) {
      step("wasm-fetch-intercept " + url);
      return loadWasmBytes(url).then(function (bytes) {
        return new Response(bytes.slice(0), {
          status: 200,
          headers: { "Content-Type": "application/wasm" },
        });
      });
    }
    return boot.originalFetch(input, init);
  };

  function relaxStylesheet(link) {
    if (!link || link.tagName !== "LINK") return;
    var rel = (link.getAttribute("rel") || "").toLowerCase();
    if (rel.indexOf("stylesheet") === -1 || link.dataset.bootAsync === "1") return;
    link.dataset.bootAsync = "1";
    link.media = "print";
    var restore = function () {
      link.media = "all";
      step("css-ready " + (link.href || ""));
    };
    link.addEventListener("load", restore);
    link.addEventListener("error", function () {
      link.media = "all";
      step("css-error " + (link.href || ""));
    });
    try {
      if (link.sheet) restore();
    } catch (e) {}
  }
  function scanLinks(root) {
    var links = (root || document).querySelectorAll("link");
    for (var i = 0; i < links.length; i++) relaxStylesheet(links[i]);
  }
  if (window.MutationObserver) {
    new MutationObserver(function (records) {
      for (var i = 0; i < records.length; i++) {
        var nodes = records[i].addedNodes;
        for (var j = 0; j < nodes.length; j++) {
          var node = nodes[j];
          if (node.tagName === "LINK") relaxStylesheet(node);
          if (node.querySelectorAll) scanLinks(node);
        }
      }
    }).observe(document.documentElement, { childList: true, subtree: true });
  }

  if (window.WebAssembly) {
    WebAssembly.instantiateStreaming = function (source, imports) {
      return Promise.resolve(source).then(function (input) {
        var url = input && input.url ? input.url : "";
        step("wasm-instantiate " + url);
        var bytesPromise =
          input && typeof input.arrayBuffer === "function" ? input.arrayBuffer() : loadWasmBytes(url);
        return bytesPromise.then(function (bytes) {
          if (!isWasmMagic(bytes)) throw new Error("wasm body is not a module");
          return WebAssembly.instantiate(bytes, imports);
        });
      });
    };
  }

  function registerWorker() {
    if (!navigator.serviceWorker) return;
    navigator.serviceWorker
      .register(absUrl("sw.js"), { scope: absUrl("./"), updateViaCache: "none" })
      .then(function () {
        step("sw-registered");
      })
      .catch(function (err) {
        addError("sw " + textOf(err));
      });
  }
  registerWorker();

  window.addEventListener("TrunkApplicationStarted", function () {
    boot.started = true;
    step("trunk-started");
    var node = document.getElementById("boot");
    if (node) node.remove();
  });
  window.addEventListener(
    "error",
    function (event) {
      var target = event.target;
      if (target && target !== window && (target.tagName === "SCRIPT" || target.tagName === "LINK")) {
        var url = target.src || target.href || "";
        var kind = target.tagName === "SCRIPT" ? "js" : target.rel || "link";
        boot.assets.push(stamp() + " failed " + kind + " " + url);
        addError("asset " + kind + " " + url);
        if (target.tagName === "SCRIPT" || (target.rel || "").indexOf("modulepreload") !== -1) {
          boot.showFailure();
        }
        boot.refreshLog();
        return;
      }
      addError(
        "script " + (event.message || "error") + " " + (event.filename || "") + ":" + (event.lineno || 0)
      );
      if (!boot.started) boot.showFailure();
      boot.refreshLog();
    },
    true
  );
  window.addEventListener("unhandledrejection", function (event) {
    var reason = event && event.reason;
    boot.rejections.push(stamp() + " " + textOf(reason));
    boot.showFailure();
    boot.refreshLog();
  });

  function discoverAndProbe() {
    scanLinks(document);
    var title = document.getElementById("boot-title");
    if (title) title.textContent = copy.title;
    if (boot.pendingFailure) boot.showFailure();
    step("dom-ready");
    boot.originalFetch("version.json", { cache: "no-store" })
      .then(function (response) {
        return response.ok ? response.json() : null;
      })
      .then(function (data) {
        if (data && data.version) boot.version = data.version;
        step("version " + boot.version);
        boot.refreshLog();
      })
      .catch(function (err) {
        addError("version.json " + textOf(err));
        boot.refreshLog();
      });
  }
  window.setTimeout(function () {
    if (boot.started) return;
    boot.timeoutFired = true;
    step("timeout-15000");
    boot.probeShell();
    boot.showFailure();
  }, 15000);
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", discoverAndProbe);
  } else {
    discoverAndProbe();
  }
})();
