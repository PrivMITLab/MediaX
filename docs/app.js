/* MediaX showcase site — tiny, dependency-free interactions. */
(function () {
  "use strict";

  var REPO = "https://github.com/PrivMITLab/MediaX";
  var SEMVER = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;
  var version = window.MEDIAX_VERSION || "";
  if (!SEMVER.test(version)) version = "";
  var RELEASES = version ? REPO + "/releases/tag/v" + version : REPO + "/releases";
  function assetUrl(suffix) {
    // Download hrefs are baked into the HTML by scripts/version.py sync.
    // JavaScript only picks one of those safe, same-origin-derived URLs.
    var link = document.querySelector('[data-dl-asset="' + suffix + '"]');
    return link && link.href ? link.href : RELEASES;
  }

  // Fill every version marker from docs/version.js.
  function paintVersions() {
    if (!version) return;
    document.querySelectorAll("[data-app-version]").forEach(function (el) {
      el.textContent = el.hasAttribute("data-raw") ? version : "v" + version;
    });
  }

  // OS-aware primary download button.
  function detectOS() {
    var ua = (navigator.userAgent || "").toLowerCase();
    var plat = (navigator.platform || "").toLowerCase();
    if (/android/.test(ua)) return "android";
    if (/iphone|ipad|ipod/.test(ua)) return "other";
    if (/win/.test(ua) || /win/.test(plat)) return "windows";
    if (/mac/.test(ua) || /mac/.test(plat)) return "macos";
    if (/linux|x11/.test(ua) || /linux/.test(plat)) return "linux";
    return "other";
  }

  var OS_INFO = {
    windows: {
      label: "Download for Windows",
      href: assetUrl("Windows-x64-Setup.exe"),
      note: "Detected Windows — grab the installer (or portable .zip below). Unsigned build; see the Windows help section."
    },
    android: {
      label: "Download for Android",
      href: assetUrl("Android-arm64.apk"),
      note: "Detected Android — install the ARM64 APK (Android 11+)."
    },
    macos: {
      label: "Download for macOS",
      href: assetUrl("macOS-arm64.tar.gz"),
      note: "Detected macOS — Apple Silicon archive (.tar.gz)."
    },
    linux: {
      label: "Download for Linux",
      href: assetUrl("Linux-x64.tar.gz"),
      note: "Detected Linux — x86_64 archive (.tar.gz)."
    },
    other: {
      label: "Download latest release",
      href: RELEASES,
      note: "Windows 10/11 · Linux · macOS · Android 11+ — pick your platform below."
    }
  };

  function wireOS() {
    var os = detectOS();
    var info = OS_INFO[os];
    var cta = document.getElementById("cta-primary");
    var note = document.getElementById("os-note");
    if (cta) cta.setAttribute("href", info.href);
    var label = document.getElementById("cta-label");
    if (label) label.textContent = info.label;
    if (note) note.textContent = info.note;
  }

  // Theme toggle (persisted; defaults to dark).
  function wireTheme() {
    var root = document.documentElement;
    var saved = null;
    try {
      saved = localStorage.getItem("mediax-theme");
    } catch (e) {}
    if (saved === "light") root.setAttribute("data-theme", "light");
    function sync() {
      var light = root.getAttribute("data-theme") === "light";
      document.querySelectorAll("[data-theme-toggle]").forEach(function (btn) {
        btn.setAttribute("aria-label", light ? "Switch to dark theme" : "Switch to light theme");
        btn.setAttribute("title", light ? "Switch to dark theme" : "Switch to light theme");
      });
    }
    sync();
    document.querySelectorAll("[data-theme-toggle]").forEach(function (btn) {
      btn.addEventListener("click", function () {
        var light = root.getAttribute("data-theme") === "light";
        if (light) root.removeAttribute("data-theme");
        else root.setAttribute("data-theme", "light");
        try {
          localStorage.setItem("mediax-theme", light ? "dark" : "light");
        } catch (e) {}
        sync();
      });
    });
  }

  // Mobile nav + scrolled nav border.
  function wireNav() {
    var nav = document.getElementById("nav");
    var links = document.getElementById("nav-links");
    var toggle = document.getElementById("nav-toggle");
    if (toggle && links) {
      toggle.addEventListener("click", function () {
        var open = links.classList.toggle("open");
        toggle.setAttribute("aria-expanded", open ? "true" : "false");
      });
      links.querySelectorAll("a").forEach(function (a) {
        a.addEventListener("click", function () {
          links.classList.remove("open");
          toggle.setAttribute("aria-expanded", "false");
        });
      });
    }
    if (nav) {
      var onScroll = function () {
        nav.classList.toggle("scrolled", window.scrollY > 8);
      };
      window.addEventListener("scroll", onScroll, { passive: true });
      onScroll();
    }
  }

  // Reveal-on-scroll; content is always visible when JS/observer is missing.
  function wireReveal() {
    var els = document.querySelectorAll(".reveal");
    if (!("IntersectionObserver" in window)) {
      els.forEach(function (el) {
        el.classList.add("in");
      });
      return;
    }
    var io = new IntersectionObserver(
      function (entries) {
        entries.forEach(function (entry) {
          if (entry.isIntersecting) {
            entry.target.classList.add("in");
            io.unobserve(entry.target);
          }
        });
      },
      { rootMargin: "0px 0px -8% 0px", threshold: 0.06 }
    );
    els.forEach(function (el) {
      io.observe(el);
    });
  }

  // Screenshot lightbox: click any screenshot to view it full-size.
  function wireLightbox() {
    var box = document.getElementById("lightbox");
    var img = document.getElementById("lb-img");
    var title = document.getElementById("lb-title");
    var caption = document.getElementById("lb-caption");
    var buttons = Array.prototype.slice.call(document.querySelectorAll(".shot-btn"));
    if (!box || !img || !buttons.length) return;
    var index = 0;
    var lastFocus = null;

    function render() {
      var btn = buttons[index];
      var shot = btn.getAttribute("data-shot") || "";
      img.src = shot;
      img.alt = btn.querySelector("img") ? btn.querySelector("img").alt : "";
      if (title) title.textContent = btn.getAttribute("data-title") || "";
      if (caption) caption.textContent = btn.getAttribute("data-caption") || "";
      img.style.objectFit = "contain";
    }
    function open(i) {
      index = (i + buttons.length) % buttons.length;
      lastFocus = document.activeElement;
      render();
      box.hidden = false;
      document.body.style.overflow = "hidden";
    }
    function close() {
      box.hidden = true;
      document.body.style.overflow = "";
      if (lastFocus && lastFocus.focus) lastFocus.focus();
    }
    function step(delta) {
      index = (index + delta + buttons.length) % buttons.length;
      render();
    }

    buttons.forEach(function (btn, i) {
      btn.addEventListener("click", function () {
        open(i);
      });
    });
    box.querySelectorAll("[data-lb-close]").forEach(function (el) {
      el.addEventListener("click", close);
    });
    box.querySelectorAll("[data-lb-prev]").forEach(function (el) {
      el.addEventListener("click", function (e) {
        e.stopPropagation();
        step(-1);
      });
    });
    box.querySelectorAll("[data-lb-next]").forEach(function (el) {
      el.addEventListener("click", function (e) {
        e.stopPropagation();
        step(1);
      });
    });
    box.addEventListener("click", function (e) {
      if (e.target === box) close();
    });
    document.addEventListener("keydown", function (e) {
      if (box.hidden) return;
      if (e.key === "Escape") close();
      else if (e.key === "ArrowLeft") step(-1);
      else if (e.key === "ArrowRight") step(1);
    });
  }

  // Render the changelog generated from CHANGELOG.md by scripts/generate_site_data.py.
  function renderChangelog() {
    var host = document.getElementById("changelog-list");
    var releases = window.MEDIAX_CHANGELOG || [];
    if (!host) return;
    if (!releases.length) {
      host.textContent = "Changelog data is generated during the Pages deployment.";
      return;
    }
    host.textContent = "";
    releases.forEach(function (rel, index) {
      var article = document.createElement("article");
      article.className = "changelog-release reveal" + (index === 0 ? " is-latest" : "");

      var head = document.createElement("div");
      head.className = "cl-head";
      var title = document.createElement("div");
      title.className = "cl-title";
      var dot = document.createElement("span");
      dot.className = "cl-dot";
      var label = document.createElement("b");
      label.textContent = rel.version === "Unreleased" ? "Unreleased" : "v" + rel.version;
      var date = document.createElement("span");
      date.className = "cl-date";
      date.textContent = rel.date || "";
      title.appendChild(dot);
      title.appendChild(label);
      title.appendChild(date);
      var link = document.createElement("a");
      link.className = "cl-release-link";
      link.href = rel.url;
      link.target = "_blank";
      link.rel = "noopener";
      link.textContent = "GitHub Release ↗";
      head.appendChild(title);
      head.appendChild(link);

      var grid = document.createElement("div");
      grid.className = "cl-grid";
      (rel.groups || []).forEach(function (group) {
        var card = document.createElement("div");
        card.className = "cl-card tone-" + (group.tone || "features");
        var heading = document.createElement("h3");
        heading.textContent = group.title;
        var list = document.createElement("ul");
        (group.items || []).forEach(function (item) {
          var li = document.createElement("li");
          li.textContent = item;
          list.appendChild(li);
        });
        card.appendChild(heading);
        card.appendChild(list);
        grid.appendChild(card);
      });

      article.appendChild(head);
      article.appendChild(grid);
      if (index > 0) {
        article.hidden = true;
        article.classList.add("older");
      }
      host.appendChild(article);
    });
    var older = host.querySelectorAll(".changelog-release.older");
    if (older.length) {
      var more = document.createElement("button");
      more.type = "button";
      more.className = "btn btn-ghost btn-sm changelog-more";
      more.textContent = "Show older releases (" + older.length + ")";
      more.addEventListener("click", function () {
        var reveal = older[0].hidden;
        older.forEach(function (el) { el.hidden = !reveal; });
        more.textContent = reveal
          ? "Hide older releases"
          : "Show older releases (" + older.length + ")";
      });
      host.appendChild(more);
    }
  }

  // Render the documentation hub generated from docs/guides/*.md.
  function renderDocs() {
    var host = document.getElementById("docs-list");
    var view = document.getElementById("docs-view");
    var input = document.getElementById("docs-filter-input");
    var docs = window.MEDIAX_DOCS || [];
    if (!host || !view) return;

    function select(doc) {
      view.textContent = "";
      var top = document.createElement("div");
      top.className = "dv-top";
      var name = document.createElement("div");
      name.className = "dv-name";
      var cat = document.createElement("span");
      cat.className = "dv-cat";
      cat.textContent = doc.category;
      var h = document.createElement("h3");
      h.textContent = doc.title;
      name.appendChild(cat);
      name.appendChild(h);
      var actions = document.createElement("div");
      actions.className = "dv-actions";
      var copy = document.createElement("button");
      copy.type = "button";
      copy.className = "btn btn-primary btn-sm";
      copy.textContent = "Copy raw";
      var rawUrl = "https://raw.githubusercontent.com/PrivMITLab/MediaX/main/" + doc.path;
      copy.addEventListener("click", function () {
        if (!navigator.clipboard || !navigator.clipboard.writeText) {
          window.open(rawUrl, "_blank", "noopener");
          return;
        }
        fetch(rawUrl)
          .then(function (r) {
            if (!r.ok) throw new Error("raw guide unavailable");
            return r.text();
          })
          .then(function (text) { return navigator.clipboard.writeText(text); })
          .then(function () {
            copy.textContent = "Copied!";
            setTimeout(function () { copy.textContent = "Copy raw"; }, 1600);
          })
          .catch(function () { window.open(rawUrl, "_blank", "noopener"); });
      });
      var open = document.createElement("a");
      open.className = "btn btn-ghost btn-sm";
      open.href = "https://github.com/PrivMITLab/MediaX/blob/main/" + doc.path;
      open.target = "_blank";
      open.rel = "noopener";
      open.textContent = "Open on GitHub ↗";
      actions.appendChild(copy);
      actions.appendChild(open);
      top.appendChild(name);
      top.appendChild(actions);

      var meta = document.createElement("p");
      meta.className = "dv-path";
      meta.textContent = doc.path;

      var secs = document.createElement("div");
      secs.className = "dv-sections";
      (doc.sections || []).forEach(function (section, i) {
        var chip = document.createElement("span");
        chip.className = "dv-chip";
        chip.textContent = (i + 1) + ". " + section;
        secs.appendChild(chip);
      });
      view.appendChild(top);
      view.appendChild(meta);
      view.appendChild(secs);
      Array.prototype.forEach.call(host.querySelectorAll("button"), function (b) {
        b.classList.toggle("active", b.getAttribute("data-doc-path") === doc.path);
      });
    }

    function paint(filter) {
      var needle = (filter || "").toLowerCase().trim();
      host.textContent = "";
      var shown = docs.filter(function (doc) {
        return !needle || (doc.title + " " + doc.category + " " + doc.path).toLowerCase().indexOf(needle) !== -1;
      });
      shown.forEach(function (doc) {
        var btn = document.createElement("button");
        btn.type = "button";
        btn.className = "docs-item";
        btn.setAttribute("data-doc-path", doc.path);
        var b = document.createElement("b");
        b.textContent = doc.title;
        var s = document.createElement("span");
        s.textContent = doc.category;
        btn.appendChild(b);
        btn.appendChild(s);
        btn.addEventListener("click", function () { select(doc); });
        host.appendChild(btn);
      });
      if (shown.length) select(shown[0]);
      else view.textContent = "No guide matches that filter.";
    }

    if (input) input.addEventListener("input", function () { paint(input.value); });
    paint("");
  }

  function detectSeason(month) {
    if (month === 2 || month === 3 || month === 4) return "spring";
    if (month === 5 || month === 6 || month === 7) return "summer";
    if (month === 8 || month === 9) return "autumn";
    return "winter";
  }

  function wireWinter() {
    var canvas = document.getElementById("winter-canvas");
    var toggle = document.querySelector("[data-winter-toggle]");
    if (!canvas || !canvas.getContext) return;

    var reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    var season = detectSeason(new Date().getMonth());
    var labels = {
      winter: "Winter snow",
      spring: "Spring petals",
      summer: "Summer glow",
      autumn: "Autumn leaves",
    };
    var saved = null;
    try {
      saved = window.localStorage.getItem("mediax-season-fx");
    } catch (_) {}

    // Auto-start for every season unless user explicitly turned it off.
    var enabled = !reduced && (saved === null ? true : saved === "1");
    var ctx = canvas.getContext("2d");
    var items = [];
    var rafId = 0;
    var width = 0;
    var height = 0;
    var tick = 0;

    function itemCount() {
      var base = Math.round(window.innerWidth / 22);
      if (season === "autumn" || season === "spring") return Math.min(44, Math.max(18, Math.round(base * 0.65)));
      if (season === "summer") return Math.min(48, Math.max(20, Math.round(base * 0.7)));
      return Math.min(72, Math.max(28, base));
    }

    function makeItem(randomY) {
      var depth = 0.3 + Math.random() * 0.7;
      var falling = season !== "summer";
      // Winter mixes real 6-point crystalline flakes (~45%) with soft bokeh discs.
      var kind = season === "winter" ? (Math.random() < 0.45 ? "crystal" : "bokeh") : season;
      var baseR =
        season === "winter"
          ? kind === "crystal"
            ? 3.8 + depth * 6.8
            : 1.1 + depth * 3.4
          : 2.2 + depth * 4.0;
      return {
        x: Math.random() * width,
        y: randomY
          ? Math.random() * height
          : falling
            ? -22 - Math.random() * 40
            : height + 14 + Math.random() * 30,
        r: baseR,
        depth: depth,
        kind: kind,
        vy: falling ? 0.32 + depth * 0.95 : -(0.18 + depth * 0.36),
        drift: 0.25 + Math.random() * 0.65,
        phase: Math.random() * Math.PI * 2,
        rot: Math.random() * Math.PI * 2,
        vrot: (Math.random() - 0.5) * (kind === "crystal" ? 0.014 : 0.03),
        alpha: kind === "crystal" ? 0.32 + depth * 0.52 : 0.16 + depth * 0.46,
      };
    }

    function resize() {
      var dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      var target = itemCount();
      while (items.length < target) items.push(makeItem(true));
      if (items.length > target) items.length = target;
    }

    function drawCrystal(x, y, r, rot, color, alpha) {
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(rot);
      ctx.strokeStyle = color;
      ctx.globalAlpha = alpha;
      ctx.lineCap = "round";
      ctx.lineWidth = Math.max(0.75, r * 0.11);
      var arm = r;
      var branch = r * 0.36;
      for (var i = 0; i < 6; i++) {
        ctx.beginPath();
        ctx.moveTo(0, 0);
        ctx.lineTo(0, -arm);
        // Side barbs for authentic crystalline look
        ctx.moveTo(0, -arm * 0.62);
        ctx.lineTo(-branch * 0.65, -arm * 0.82);
        ctx.moveTo(0, -arm * 0.62);
        ctx.lineTo(branch * 0.65, -arm * 0.82);
        ctx.stroke();
        ctx.rotate(Math.PI / 3);
      }
      ctx.restore();
    }

    function drawItem(f, isLight) {
      if (season === "winter") {
        if (f.kind === "crystal") {
          var cColor = isLight ? "#0284c7" : "#e0f2fe";
          drawCrystal(f.x, f.y, f.r, f.rot, cColor, f.alpha);
        } else {
          // Soft depth-of-field bokeh snow orb using radial gradient (no costly CSS blur)
          var g = ctx.createRadialGradient(f.x, f.y, 0, f.x, f.y, f.r * 1.45);
          if (isLight) {
            g.addColorStop(0, "rgba(56, 139, 204, " + (f.alpha * 0.55).toFixed(3) + ")");
            g.addColorStop(1, "rgba(56, 139, 204, 0)");
          } else {
            g.addColorStop(0, "rgba(224, 242, 254, " + f.alpha.toFixed(3) + ")");
            g.addColorStop(0.55, "rgba(186, 230, 253, " + (f.alpha * 0.45).toFixed(3) + ")");
            g.addColorStop(1, "rgba(186, 230, 253, 0)");
          }
          ctx.beginPath();
          ctx.arc(f.x, f.y, f.r * 1.45, 0, Math.PI * 2);
          ctx.fillStyle = g;
          ctx.fill();
        }
      } else if (season === "spring") {
        ctx.save();
        ctx.translate(f.x, f.y);
        ctx.rotate(f.rot);
        ctx.beginPath();
        ctx.ellipse(0, 0, f.r * 1.15, f.r * 0.62, 0, 0, Math.PI * 2);
        ctx.fillStyle = isLight
          ? "rgba(219, 39, 119, " + (f.alpha * 0.42).toFixed(3) + ")"
          : "rgba(251, 207, 232, " + (f.alpha * 0.72).toFixed(3) + ")";
        ctx.fill();
        ctx.restore();
      } else if (season === "autumn") {
        ctx.save();
        ctx.translate(f.x, f.y);
        ctx.rotate(f.rot);
        ctx.beginPath();
        ctx.ellipse(0, 0, f.r * 1.25, f.r * 0.58, 0, 0, Math.PI * 2);
        ctx.fillStyle = isLight
          ? "rgba(194, 65, 12, " + (f.alpha * 0.55).toFixed(3) + ")"
          : "rgba(251, 146, 60, " + (f.alpha * 0.78).toFixed(3) + ")";
        ctx.fill();
        ctx.restore();
      } else {
        var pulse = 0.55 + Math.sin(tick * 3 + f.phase) * 0.45;
        ctx.beginPath();
        ctx.arc(f.x, f.y, f.r * 0.68, 0, Math.PI * 2);
        ctx.fillStyle = isLight
          ? "rgba(217, 119, 6, " + (f.alpha * pulse * 0.45).toFixed(3) + ")"
          : "rgba(253, 224, 71, " + (f.alpha * pulse * 0.72).toFixed(3) + ")";
        ctx.fill();
      }
    }

    function step() {
      if (!enabled || document.hidden) {
        rafId = 0;
        return;
      }
      tick += 0.008;
      var breeze = Math.sin(tick) * (season === "summer" ? 0.14 : 0.32);
      var isLight = document.documentElement.getAttribute("data-theme") === "light";
      ctx.clearRect(0, 0, width, height);

      for (var i = 0; i < items.length; i++) {
        var f = items[i];
        f.y += f.vy;
        f.x += Math.sin(tick * 1.4 + f.phase) * f.drift + breeze;
        f.rot += f.vrot;

        if (season === "summer" ? f.y < -14 : f.y > height + 14) {
          items[i] = makeItem(false);
          f = items[i];
        } else if (f.x > width + 14) {
          f.x = -10;
        } else if (f.x < -14) {
          f.x = width + 10;
        }
        drawItem(f, isLight);
      }
      rafId = window.requestAnimationFrame(step);
    }

    function sync() {
      var root = document.documentElement;
      root.classList.remove("season-winter", "season-spring", "season-summer", "season-autumn");
      root.classList.add("season-" + season);
      root.classList.toggle("winter-on", enabled);
      if (toggle) {
        toggle.setAttribute("aria-pressed", enabled ? "true" : "false");
        toggle.title = enabled
          ? "Turn off " + labels[season]
          : "Turn on " + labels[season];
      }
      if (enabled && !document.hidden) {
        if (!rafId) {
          resize();
          rafId = window.requestAnimationFrame(step);
        }
      } else {
        if (rafId) {
          window.cancelAnimationFrame(rafId);
          rafId = 0;
        }
        ctx.clearRect(0, 0, width, height);
      }
    }

    if (toggle) {
      if (reduced) {
        toggle.style.display = "none";
      } else {
        toggle.addEventListener("click", function () {
          enabled = !enabled;
          try {
            window.localStorage.setItem("mediax-season-fx", enabled ? "1" : "0");
          } catch (_) {}
          sync();
        });
      }
    }

    window.addEventListener("resize", function () {
      if (enabled) resize();
    });
    document.addEventListener("visibilitychange", function () {
      if (!document.hidden && enabled && !rafId) {
        rafId = window.requestAnimationFrame(step);
      }
    });

    resize();
    sync();
  }

  function wirePlatformTabs() {
    var tabs = Array.prototype.slice.call(document.querySelectorAll("[data-platform-tab]"));
    var panels = Array.prototype.slice.call(document.querySelectorAll("[data-platform-panel]"));
    if (!tabs.length || !panels.length) return;

    function activate(platform) {
      tabs.forEach(function (tab) {
        var on = tab.getAttribute("data-platform-tab") === platform;
        tab.classList.toggle("active", on);
        tab.setAttribute("aria-selected", on ? "true" : "false");
      });
      panels.forEach(function (panel) {
        var on = panel.getAttribute("data-platform-panel") === platform;
        if (on) panel.removeAttribute("hidden");
        else panel.setAttribute("hidden", "");
      });
    }

    tabs.forEach(function (tab) {
      tab.addEventListener("click", function () {
        activate(tab.getAttribute("data-platform-tab"));
      });
    });
  }

  function init() {
    paintVersions();
    wireOS();
    renderChangelog();
    renderDocs();
    wireTheme();
    wireWinter();
    wirePlatformTabs();
    wireNav();
    wireReveal();
    wireLightbox();
    var year = document.getElementById("year");
    if (year) year.textContent = String(new Date().getFullYear());
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
