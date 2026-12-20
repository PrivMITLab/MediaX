/* MediaX showcase site — tiny, dependency-free interactions. */
(function () {
  "use strict";

  var REPO = "https://github.com/PrivMITLab/MediaX";
  var version = window.MEDIAX_VERSION || "";
  var RELEASES = version ? REPO + "/releases/tag/v" + version : REPO + "/releases";
  var REL = version ? REPO + "/releases/download/v" + version + "/" : REPO + "/releases";

  function assetUrl(suffix) {
    if (!version) return REPO + "/releases";
    return REL + "MediaX-" + version + "-" + suffix;
  }

  // Fill every version marker and versioned download asset URL from docs/version.js.
  function paintVersions() {
    if (!version) return;
    document.querySelectorAll("[data-app-version]").forEach(function (el) {
      el.textContent = el.hasAttribute("data-raw") ? version : "v" + version;
    });
    document.querySelectorAll("[data-dl-asset]").forEach(function (el) {
      var suffix = el.getAttribute("data-dl-asset");
      if (suffix) el.setAttribute("href", assetUrl(suffix));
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
      note: "Detected <strong>Windows</strong> — grab the installer (or portable <code>.zip</code> below). Unsigned pre-release."
    },
    android: {
      label: "Download for Android",
      href: assetUrl("Android-arm64.apk"),
      note: "Detected <strong>Android</strong> — install the ARM64 APK (Android 11+)."
    },
    macos: {
      label: "Download for macOS",
      href: assetUrl("macOS-arm64.tar.gz"),
      note: "Detected <strong>macOS</strong> — Apple Silicon archive (<code>.tar.gz</code>)."
    },
    linux: {
      label: "Download for Linux",
      href: assetUrl("Linux-x64.tar.gz"),
      note: "Detected <strong>Linux</strong> — x86_64 archive (<code>.tar.gz</code>)."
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
    if (note) note.innerHTML = info.note;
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

  function init() {
    paintVersions();
    wireOS();
    wireTheme();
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
