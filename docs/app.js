/* MediaX showcase site — tiny, dependency-free interactions. */
(function () {
  "use strict";

  var REPO = "https://github.com/PrivMITLab/MediaX";
  var REL = REPO + "/releases/latest/download/";
  var RELEASES = REPO + "/releases/latest";
  var version = window.MEDIAX_VERSION || "";

  // Fill every version marker from the SSOT-synced docs/version.js.
  function paintVersions() {
    if (!version) return;
    document.querySelectorAll("[data-app-version]").forEach(function (el) {
      // Markers carry a leading "v" (e.g. "v0.1.0-alpha.1"); optional data-raw shows the bare semver.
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
      href: REL + "MediaX-Setup.exe",
      note: "Detected <strong>Windows</strong> — grab the installer. A portable <code>.exe</code> is also available."
    },
    android: {
      label: "Download for Android",
      href: REL + "MediaX-Android-arm64.apk",
      note: "Detected <strong>Android</strong> — install the ARM64 APK (Android 11+)."
    },
    macos: {
      label: "Get MediaX for macOS",
      href: RELEASES,
      note: "Detected <strong>macOS</strong> — download the release binary or build from source (see docs)."
    },
    linux: {
      label: "Get MediaX for Linux",
      href: RELEASES,
      note: "Detected <strong>Linux</strong> — download the release binary or build from source (see docs)."
    },
    other: {
      label: "Download latest release",
      href: RELEASES,
      note: "Windows 10/11 · Linux · macOS · Android 11+ — pick your platform on the releases page."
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

  function init() {
    paintVersions();
    wireOS();
    wireTheme();
    wireNav();
    wireReveal();
    var year = document.getElementById("year");
    if (year) year.textContent = String(new Date().getFullYear());
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
