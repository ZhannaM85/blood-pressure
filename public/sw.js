/* Cache the last working Trunk shell so a later open does not need a fresh hashed-file fetch. */
/* BP_SHELL_VERSION */
var SHELL_VERSION = "dev";
/* BP_PRECACHE */
var PRECACHE = [
  "./",
  "./index.html",
  "./boot.js",
  "./boot-ui.js",
  "./manifest.webmanifest",
  "./icon.svg",
  "./icon-192.png",
  "./icon-512.png",
];

var CACHE_PREFIX = "bp-shell-";
var CACHE = CACHE_PREFIX + SHELL_VERSION;

function scopedUrl(path) {
  return new URL(path, self.registration.scope).href;
}

function isVersionRequest(url) {
  return url.pathname.endsWith("/version.json") || url.pathname.endsWith("version.json");
}

function isShellAsset(url) {
  if (url.origin !== self.location.origin) return false;
  if (isVersionRequest(url)) return false;
  var path = url.pathname;
  if (path.endsWith("/sw.js")) return false;
  return (
    path.endsWith("/") ||
    /\.(?:html|js|css|wasm|bin|webmanifest|png|svg)$/i.test(path)
  );
}

function unique(urls) {
  var seen = {};
  var out = [];
  for (var i = 0; i < urls.length; i++) {
    var url = urls[i];
    if (!url || seen[url]) continue;
    seen[url] = true;
    out.push(url);
  }
  return out;
}

function discoverFromHtml(html, base) {
  var urls = [];
  var attr = /(?:href|src)=["']([^"']+)["']/gi;
  var match;
  while ((match = attr.exec(html))) {
    urls.push(match[1]);
  }
  var fromImport = /from\s+["']([^"']+)["']/g;
  while ((match = fromImport.exec(html))) {
    urls.push(match[1]);
  }
  var wasmPath = /module_or_path:\s*["']([^"']+)["']/g;
  while ((match = wasmPath.exec(html))) {
    urls.push(match[1]);
    urls.push(match[1].replace(/\.wasm(?=[?#]|$)/i, ".bin"));
  }
  return urls
    .map(function (href) {
      try {
        return new URL(href, base).href;
      } catch (e) {
        return "";
      }
    })
    .filter(function (href) {
      if (!href) return false;
      try {
        var url = new URL(href);
        return isShellAsset(url);
      } catch (e) {
        return false;
      }
    });
}

function fetchOk(url) {
  return fetch(url, { cache: "reload", credentials: "same-origin" }).then(function (response) {
    if (!response || !response.ok) {
      throw new Error("precache " + url + " " + (response ? response.status : "none"));
    }
    return response;
  });
}

function precacheAll() {
  var scope = self.registration.scope;
  var indexUrl = scopedUrl("./index.html");
  return fetchOk(indexUrl)
    .then(function (indexResponse) {
      return indexResponse.text().then(function (html) {
        var urls = PRECACHE.map(scopedUrl).concat(discoverFromHtml(html, indexUrl));
        urls.push(scopedUrl("./"));
        urls.push(indexUrl);
        urls = unique(urls);
        return caches.open(CACHE).then(function (cache) {
          return cache.put(indexUrl, new Response(html, { headers: { "Content-Type": "text/html; charset=utf-8" } })).then(
            function () {
              return cache.put(scopedUrl("./"), new Response(html, { headers: { "Content-Type": "text/html; charset=utf-8" } }));
            }
          ).then(function () {
            return Promise.all(
              urls.map(function (url) {
                if (url === indexUrl || url === scopedUrl("./")) return Promise.resolve();
                return fetchOk(url).then(function (response) {
                  return cache.put(url, response);
                });
              })
            );
          });
        });
      });
    });
}

function matchCached(request) {
  return caches.open(CACHE).then(function (cache) {
    return cache.match(request, { ignoreSearch: true }).then(function (cached) {
      if (cached) return cached;
      return cache.match(request.url, { ignoreSearch: true });
    });
  }).then(function (cached) {
    if (cached) return cached;
    return caches.match(request, { ignoreSearch: true });
  });
}

function cachedIndex() {
  return matchCached(scopedUrl("./index.html")).then(function (cached) {
    return cached || matchCached(scopedUrl("./"));
  });
}

self.addEventListener("install", function (event) {
  event.waitUntil(
    precacheAll().then(function () {
      return self.skipWaiting();
    })
  );
});

self.addEventListener("activate", function (event) {
  event.waitUntil(
    caches
      .keys()
      .then(function (keys) {
        return Promise.all(
          keys
            .filter(function (key) {
              return key.indexOf(CACHE_PREFIX) === 0 && key !== CACHE;
            })
            .map(function (key) {
              return caches.delete(key);
            })
        );
      })
      .then(function () {
        return self.clients.claim();
      })
  );
});

self.addEventListener("fetch", function (event) {
  var request = event.request;
  if (request.method !== "GET") return;

  var url;
  try {
    url = new URL(request.url);
  } catch (e) {
    return;
  }
  if (url.origin !== self.location.origin) return;
  if (isVersionRequest(url)) return;

  if (request.mode === "navigate") {
    event.respondWith(
      cachedIndex().then(function (cached) {
        if (cached) return cached;
        return fetch(request).then(function (response) {
          if (response && response.ok) {
            var copy = response.clone();
            caches.open(CACHE).then(function (cache) {
              cache.put(scopedUrl("./index.html"), copy.clone());
              cache.put(scopedUrl("./"), copy);
            });
          }
          return response;
        });
      })
    );
    return;
  }

  if (!isShellAsset(url)) return;

  event.respondWith(
    matchCached(request).then(function (cached) {
      if (cached) return cached;
      return fetch(request)
        .then(function (response) {
          if (response && response.ok) {
            var copy = response.clone();
            caches.open(CACHE).then(function (cache) {
              cache.put(request, copy);
            });
            return response;
          }
          return matchCached(request).then(function (fallback) {
            return fallback || response;
          });
        })
        .catch(function () {
          return matchCached(request);
        });
    })
  );
});
