// The player (EPIC-26): the author's recording, from any heading that has one.
// Bower writes this file beside the recordings.
//
// The page works without it: each control is a link to the recording at its
// start. This script moves the control into its heading, and plays the section
// in one bar at the foot of the page. It never starts on its own, and stops
// where the section does. Position and speed are remembered in this browser,
// per book; where storage is refused, they are forgotten.

// `rem` alone is too small: mdBook's root is 62.5%.
const STYLE = `
.bower-play { margin-inline-start: 0.5em; padding: 0.1em 0.6em; font: inherit; font-size: max(14px, 0.875rem);
  line-height: 1.4; vertical-align: middle; cursor: pointer; color: var(--links, #20609f);
  background: transparent; border: 1px solid currentcolor; border-radius: 1em; }
.bower-play:hover, .bower-play[aria-pressed="true"] { color: var(--bg, #fff); background: var(--links, #20609f); }
.bower-playing { background: linear-gradient(var(--links, #20609f), var(--links, #20609f)) left bottom / 100% 2px no-repeat; }
.bower-player { position: fixed; inset: auto 0 0 0; z-index: 200; display: flex; flex-wrap: wrap;
  gap: 0.4em 0.8em; align-items: center; padding: 0.6em 1em; font-size: max(14px, 0.875rem);
  color: var(--fg, #000); background: var(--bg, #fff); border-top: 1px solid var(--quote-border, #ccc); }
.bower-player[hidden] { display: none; }
.bower-player button, .bower-player select { min-height: 2.2em; font: inherit; color: inherit;
  background: transparent; border: 1px solid var(--quote-border, #ccc); border-radius: 4px; cursor: pointer; }
.bower-player select option { color: var(--fg, #000); background: var(--bg, #fff); }
.bower-player-toggle { min-width: 4.5em; }
.bower-player-title { flex: 1 1 10em; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.bower-player input { flex: 4 1 12em; min-width: 0; accent-color: var(--links, #20609f); }
.bower-player-time { font-variant-numeric: tabular-nums; }
.bower-has-player main { padding-bottom: 6em; }
.bower-video video { max-width: 100%; }
@media print { .bower-play, .bower-player, .bower-listen, .bower-video { display: none !important; } }
`;

const SPEEDS = [0.75, 1, 1.25, 1.5, 1.75, 2];

/** This book's key in storage: the site's root, which holds `media/`. */
const KEY = `bower-media:${new URL("..", import.meta.url).pathname}`;

function recall() {
  try {
    return JSON.parse(localStorage.getItem(KEY)) || {};
  } catch {
    return {};
  }
}

function remember(change) {
  try {
    localStorage.setItem(KEY, JSON.stringify({ ...recall(), ...change }));
  } catch {
    // Private browsing, or storage full: the player works without it.
  }
}

function make(tag, props, ...children) {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
}

function clock(seconds) {
  const s = Math.max(0, Math.floor(seconds || 0));
  const mmss = `${Math.floor(s / 60) % 60}:${String(s % 60).padStart(2, "0")}`;
  return s < 3600 ? mmss : `${Math.floor(s / 3600)}:${mmss.padStart(5, "0")}`;
}

class Player {
  constructor() {
    this.audio = new Audio();
    this.audio.preload = "metadata";
    this.section = null;
    this.timer = 0;
    this.saved = 0;

    this.toggle = make("button", { type: "button", className: "bower-player-toggle" }, "Play");
    this.title = make("span", { className: "bower-player-title" });
    this.title.setAttribute("aria-live", "polite");
    this.scrub = make("input", { type: "range", min: 0, max: 0, step: 0.1, value: 0 });
    this.scrub.setAttribute("aria-label", "Position in this section");
    this.time = make("span", { className: "bower-player-time" });
    this.speed = make("select", {}, ...SPEEDS.map((s) => new Option(`${s}×`, s)));
    this.speed.setAttribute("aria-label", "Speed");
    const close = make("button", { type: "button" }, "Close");
    this.bar = make("div", { className: "bower-player", hidden: true },
      this.toggle, this.title, this.scrub, this.time, this.speed, close);
    this.bar.setAttribute("role", "region");
    this.bar.setAttribute("aria-label", "Recording");
    // mdBook turns the page on an arrow key; here an arrow moves the scrub bar.
    this.bar.addEventListener("keydown", (e) => e.stopPropagation());
    document.body.append(this.bar);

    const speed = recall().speed;
    this.setSpeed(SPEEDS.includes(speed) ? speed : 1);
    this.speed.addEventListener("change", () => {
      this.setSpeed(Number(this.speed.value));
      remember({ speed: this.audio.playbackRate });
    });
    this.toggle.addEventListener("click", () => this.press(this.section));
    close.addEventListener("click", () => this.close());
    this.scrub.addEventListener("input", () => {
      this.audio.currentTime = this.section.at + Number(this.scrub.value);
    });
    for (const event of ["play", "pause", "ended"]) {
      this.audio.addEventListener(event, () => this.show());
    }
    for (const event of ["timeupdate", "seeked", "durationchange", "ratechange", "playing"]) {
      this.audio.addEventListener(event, () => this.tick());
    }
    // Leaving the page may come before the next save, or a pause's own event.
    window.addEventListener("pagehide", () => this.keep());
    this.audio.addEventListener("error", () => {
      if (this.section) this.title.textContent = "This recording could not be loaded.";
    });
  }

  setSpeed(speed) {
    this.speed.value = String(speed);
    // A new source starts at the default rate.
    this.audio.defaultPlaybackRate = speed;
    this.audio.playbackRate = speed;
  }

  /** Where the section stops: the next mark, or the end of the file. */
  end() {
    return this.section.end ?? (Number.isFinite(this.audio.duration) ? this.audio.duration : null);
  }

  /** Put `section` in the bar, silent, at `time` or its start. */
  prime(section, time = section.at) {
    this.audio.pause();
    if (this.audio.src !== section.file) this.audio.src = section.file;
    this.section = section;
    this.seek(time);
    this.title.textContent = section.title;
    this.bar.hidden = false;
    document.documentElement.classList.add("bower-has-player");
    this.show();
    this.tick();
  }

  /** Not every browser keeps a position set before the file is known. */
  seek(time) {
    this.audio.currentTime = time;
    if (this.audio.readyState === 0) {
      const section = this.section;
      this.audio.addEventListener("loadedmetadata", () => {
        if (this.section === section && Math.abs(this.audio.currentTime - time) > 0.5) {
          this.audio.currentTime = time;
        }
      }, { once: true });
    }
  }

  /** A press on a section's button, or on the bar's own. */
  press(section) {
    if (this.section === section && !this.audio.paused) {
      this.audio.pause();
      return;
    }
    const end = this.section === section ? this.end() : null;
    if (this.section !== section) this.prime(section);
    else if (end !== null && this.audio.currentTime >= end - 0.05) this.seek(section.at);
    document.querySelectorAll(".bower-video video").forEach((v) => v.pause());
    this.audio.play().catch(() => this.show());
  }

  close() {
    this.audio.pause();
    this.section = null;
    this.bar.hidden = true;
    document.documentElement.classList.remove("bower-has-player");
    remember({ at: null });
    this.show();
  }

  show() {
    const playing = !this.audio.paused && !this.audio.ended;
    this.toggle.textContent = playing ? "Pause" : "Play";
    for (const s of sections) {
      const on = playing && s === this.section;
      s.button.setAttribute("aria-pressed", String(on));
      s.button.textContent = on ? "❚❚ Pause" : "▶ Listen";
      s.place?.classList.toggle("bower-playing", on);
    }
    if (!playing) this.keep();
  }

  tick() {
    clearTimeout(this.timer);
    if (!this.section) return;
    const { at } = this.section;
    const now = this.audio.currentTime;
    const end = this.end();
    this.scrub.max = end === null ? 0 : end - at;
    this.scrub.value = now - at;
    this.time.textContent = `${clock(now - at)} / ${end === null ? "–:––" : clock(end - at)}`;
    this.scrub.setAttribute("aria-valuetext", this.time.textContent);
    if (this.audio.paused) return;
    if (Math.abs(now - this.saved) > 5) this.keep();
    if (this.section.end === null) return;
    // `timeupdate` comes four times a second: late enough to let the next
    // heading's first word through. The last stretch is timed.
    const left = (this.section.end - now) / this.audio.playbackRate;
    if (left <= 0.02) this.audio.pause();
    else if (left < 0.6) this.timer = setTimeout(() => this.tick(), left * 1000);
  }

  keep() {
    if (!this.section) return;
    this.saved = this.audio.currentTime;
    remember({ at: { page: location.pathname, id: this.section.id, time: this.saved } });
  }
}

/** The section a link plays; its button goes into the heading above it. */
function section(link) {
  const line = link.closest(".bower-listen");
  const before = line.previousElementSibling;
  const place = before && /^H[1-6]$/.test(before.tagName) ? before : null;
  const button = make("button", { type: "button", className: "bower-play" }, "▶ Listen");
  button.setAttribute("aria-label", `Listen: ${link.dataset.title}`);
  button.addEventListener("keydown", (e) => e.stopPropagation());
  if (place) {
    place.append(button);
    line.remove();
  } else {
    link.replaceWith(button);
  }
  return {
    id: link.dataset.id,
    title: link.dataset.title,
    file: new URL(link.dataset.file, document.baseURI).href,
    at: Number(link.dataset.at),
    end: link.dataset.end === undefined ? null : Number(link.dataset.end),
    place,
    button,
  };
}

let sections = [];

function start() {
  document.head.append(make("style", { id: "bower-media-style" }, STYLE));
  if (/\/print(\.html)?$/.test(location.pathname)) {
    document.querySelectorAll(".bower-listen, .bower-video").forEach((el) => el.remove());
    return;
  }
  sections = [...document.querySelectorAll(".bower-listen a")].map(section);
  if (sections.length === 0) return;
  const player = new Player();
  for (const s of sections) s.button.addEventListener("click", () => player.press(s));
  document.querySelectorAll(".bower-video video").forEach((v) => {
    v.addEventListener("play", () => player.audio.pause());
  });

  // A link from the epub or the home page: that section, one press away.
  const id = decodeURIComponent(location.hash.slice(1));
  const asked = new URLSearchParams(location.search).has("play") && sections.find((s) => s.id === id);
  const left = recall().at;
  const resumed = left && left.page === location.pathname && sections.find((s) => s.id === left.id);
  if (asked) player.prime(asked);
  else if (resumed && left.time > resumed.at && (resumed.end === null || left.time < resumed.end - 0.5)) {
    player.prime(resumed, left.time);
  }
}

if (!document.getElementById("bower-media-style")) start();
