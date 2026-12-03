/* BASIS Phoenix CSHS — intro, alternating walk (vertical hero zones and a
   horizontal corridor), event deck, roster wall, canvas ground. */
(function () {
  "use strict";

  /* GSAP + ScrollTrigger are loaded via defer scripts in the HTML shell */
  if (window.gsap && window.ScrollTrigger) {
    gsap.registerPlugin(ScrollTrigger);
  }

  /* Reduced-motion handled centrally; update live if user toggles the setting */
  var prefersReduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  var reduceMotion = prefersReduced.matches;
  prefersReduced.addEventListener("change", function (e) {
    reduceMotion = e.matches;
    /* The walk's apply() will re-evaluate on next scroll/resize */
  });

  /* Shared walk state. The page alternates: a vertical hero zone you scroll
     down through, then a horizontal corridor whose stations cycle on scroll,
     then a second hero zone that rises over the exit — and it wraps forever. */
  var walk = {
    horizontal: false,
    scrollY: 0,
    vel: 0,
    track: null,
    spacer: null,
    vzoneA: null,
    unwrapped: 0,
    stations: [],
    segments: [],
    corridorStart: 0,
    corridorLen: 1,
    onProgress: [],
  };

  var STATION_NAMES = {
    events: "Events",
    members: "Members",
    accomplishments: "Accomplishments",
    desk: "Why join",
    exit: "Exit",
  };

  var STATION_TINTS = [
    [140, 164, 155], /* sage — arrival / zone A */
    [162, 140, 164], /* mauve — events */
    [140, 164, 155], /* sage — members */
    [147, 157, 153], /* sage-muted — accomplishments */
    [156, 147, 157], /* mauve-muted — desk */
    [140, 164, 155], /* sage — exit / loop point */
  ];

  /* stations that freeze the walk and cycle their content on scroll,
     with dwell length in viewport heights */
  var DWELL_VH = { events: 1.9, members: 2.2 };

  /* ------------------------------------------------------------------ */
  /* Opening sequence: the chapter name held fixed while code syntax in  */
  /* 37 languages mutates around it, accelerating.                       */
  /* ------------------------------------------------------------------ */

  function runIntro() {
    var intro = document.getElementById("intro");
    var dataEl = document.getElementById("intro-data");
    var preEl = document.getElementById("intro-pre");
    var postEl = document.getElementById("intro-post");
    var root = document.documentElement;

    if (!intro || !dataEl || !preEl || !postEl) {
      if (intro) finishIntro(intro, root);
      else {
        root.classList.remove("intro-pending");
        root.classList.add("intro-done");
      }
      return;
    }

    var items;
    try {
      items = JSON.parse(dataEl.textContent);
    } catch (error) {
      finishIntro(intro, root);
      return;
    }
    if (!items.length) {
      finishIntro(intro, root);
      return;
    }

    function showSyntax(item) {
      preEl.textContent = item.pre;
      postEl.textContent = item.post;
    }

    /* Reduced motion: skip animation, show final state immediately */
    if (reduceMotion) {
      showSyntax(items[items.length - 1]);
      finishIntro(intro, root);
      return;
    }

    /* Kill() fires no callbacks, so every exit path funnels through
       finish(), which owns the teardown exactly once. The phrase itself
       is static in the markup; only the syntax around it changes. */
    var finished = false;
    var tl = null;
    var fallbackTimer = 0;

    function finish() {
      if (finished) return;
      finished = true;
      if (tl) tl.kill();
      clearTimeout(fallbackTimer);
      /* Exit on the final syntax, even when skipped mid-cycle */
      showSyntax(items[items.length - 1]);
      finishIntro(intro, root);
    }

    tl = gsap.timeline({ onComplete: finish });

    items.forEach(function (item, i) {
      var progress = i / Math.max(1, items.length - 1);
      var wait = (26 + 140 * Math.pow(1 - progress, 2.2)) / 1000; /* seconds */
      tl.set(preEl, { textContent: item.pre }, i === 0 ? 0 : "+=" + wait);
      tl.set(postEl, { textContent: item.post }, "<");
    });

    /* Click/key to skip */
    intro.addEventListener("pointerdown", finish, { once: true });
    intro.addEventListener("keydown", finish, { once: true });

    /* Safety fallback */
    fallbackTimer = setTimeout(finish, 15000);
  }

  function finishIntro(intro, root) {
    if (window.__introFallback) {
      clearTimeout(window.__introFallback);
      window.__introFallback = null;
    }
    intro.classList.add("is-leaving");
    root.classList.remove("intro-pending");
    root.classList.add("intro-done");
    setTimeout(function () {
      if (intro.parentNode) intro.parentNode.removeChild(intro);
    }, 1100);
  }

  /* ------------------------------------------------------------------ */
  /* The walk: vertical hero zones in normal flow; between them a fixed  */
  /* horizontal track driven by the same scroll. Loop via scroll wrap.   */
  /* ------------------------------------------------------------------ */

  function progressOf(el, horizontal) {
    var rect = el.getBoundingClientRect();
    if (horizontal) {
      var vw = window.innerWidth;
      var span = vw + rect.width;
      return Math.min(1, Math.max(0, (vw - rect.left) / span));
    }
    var vh = window.innerHeight;
    var vspan = vh + rect.height;
    return Math.min(1, Math.max(0, (vh - rect.top) / vspan));
  }

  function setupCorridor() {
    var track = document.getElementById("track");
    var spacer = document.querySelector(".corridor-spacer");
    var vzoneA = document.querySelector(".vzone-a");
    if (!track || !spacer || !vzoneA) return;

    walk.track = track;
    walk.spacer = spacer;
    walk.vzoneA = vzoneA;

    walk.stations = Array.prototype.slice
      .call(track.querySelectorAll(".station"))
      .map(function (el) {
        return { el: el, id: el.id, name: STATION_NAMES[el.id] || el.id, yCentered: 0, progress: 0 };
      });

    var posEl = document.getElementById("walk-pos");
    var nameEl = document.getElementById("walk-name");
    var lineEl = document.getElementById("walk-line");

    var corridorStart = 0; /* scroll y where the corridor entry begins */
    var corridorEnd = 0; /* scroll y where zone B starts rising over the exit */
    var entryLen = 0; /* scroll spent on the deck sweeping in */
    var wrapAt = Infinity; /* scroll y where zone B is done and we wrap */
    var unit = Infinity; /* scroll length of one loop unit */
    var segs = []; /* corridor-internal walk/dwell segments */

    function buildMapping() {
      var vh = window.innerHeight;
      corridorStart = vzoneA.offsetHeight;
      entryLen = 0; /* no sweep: the deck sits under the hero zone, already in place */

      var deckEl = track.querySelector(".station-deck");
      var deckOff = deckEl ? deckEl.offsetLeft : 0;
      var c = 0; /* corridor-internal scroll, after the entry slide */
      segs = [];

      walk.stations.forEach(function (station, i) {
        var off = station.el.offsetLeft - deckOff;
        if (i > 0) {
          var prevOff = walk.stations[i - 1].el.offsetLeft - deckOff;
          /* integer segment lengths: fractional scroll spans (100vw stations,
             vh-fraction dwells) floor away in layout and leave maxScroll one
             pixel short of the wrap point, which kills the loop entirely */
          var span = Math.round(off - prevOff);
          segs.push({ y0: c, y1: c + span, p0: prevOff, p1: off, dwell: null });
          c += span;
        }
        station.yCentered = corridorStart + entryLen + c;
        var dwell = DWELL_VH[station.id] ? Math.round(DWELL_VH[station.id] * vh) : 0;
        if (dwell > 0) {
          segs.push({ y0: c, y1: c + dwell, p0: off, p1: off, dwell: station });
          c += dwell;
        }
      });

      corridorEnd = corridorStart + entryLen + c;
      /* zone B: the hero rises over the exit and then keeps 120px of slack
         below the viewport (its CSS height carries the same margin). The
         moment it fully covers the screen it is pixel-identical to the top
         of the page, so the wrap to y 0 is invisible — that instant IS the
         loop seam. The slack guarantees max scroll sits PAST the wrap point
         even when the browser rounds zone heights or hides a URL bar delta,
         so the wrap event always has room to fire. */
      var zoneB = document.querySelector(".vzone-b");
      var seamLen = zoneB && zoneB.offsetHeight > 0 ? zoneB.offsetHeight : vh;
      wrapAt = corridorEnd + seamLen;
      spacer.style.height = corridorEnd - corridorStart + seamLen + "px";
    }

    function mapCorridor(c) {
      for (var i = 0; i < segs.length; i++) {
        var s = segs[i];
        if (c <= s.y1 || i === segs.length - 1) {
          var t = s.y1 > s.y0 ? Math.min(1, Math.max(0, (c - s.y0) / (s.y1 - s.y0))) : 0;
          return { p: s.p0 + (s.p1 - s.p0) * t, dwell: s.dwell, t: t };
        }
      }
      return { p: 0, dwell: null, t: 0 };
    }

    var setTrackX = gsap.quickSetter(track, "x", "px");

    function apply() {
      walk.horizontal = !reduceMotion && window.innerWidth >= 900;
      document.body.classList.toggle("corridor-on", walk.horizontal);
      if (walk.horizontal) {
        buildMapping();
      } else {
        spacer.style.height = "";
        setTrackX(0);
      }
      update();
    }

    function update() {
      var y = window.scrollY;
      var delta = y - walk.scrollY;
      /* the dot floor tracks true travel so the parallax never jumps at wraps */
      walk.unwrapped += delta;
      walk.vel = delta;
      walk.scrollY = y;

      if (walk.horizontal) {
        /* loop: at the seam the screen holds the hero, identical to the top
           of the page — wrap there and the cut cannot be seen */
        if (y >= wrapAt) {
          y = y % Math.max(1, wrapAt);
          window.scrollTo({ top: y, behavior: "instant" });
          walk.scrollY = y;
        }

        var inCorridor = y >= corridorStart && y <= corridorEnd;
        document.body.classList.toggle("walk-active", inCorridor);

        if (y < corridorStart) {
          /* vertical zone A: the deck waits underneath at tx 0 and is
             revealed as the opaque hero scrolls away */
          track.style.transform = "translate3d(0, 0, 0)";
          walk.stations.forEach(function (station) {
            station.progress = 0;
          });
        } else {
          var py = y - corridorStart;
          var m = mapCorridor(py - entryLen);
          var tx = -m.p;
          walk.stations.forEach(function (station) {
            if (m.dwell === station) {
              station.progress = m.t;
            } else {
              var deckOff = (track.querySelector(".station-deck") || station.el).offsetLeft;
              var sOff = station.el.offsetLeft - deckOff;
              if (m.p < sOff - 1) station.progress = 0;
              else if (m.p > sOff + 1) station.progress = 1;
              /* at the boundary: keep the previous state */
            }
          });
          setTrackX(tx);
        }

        if (posEl) {
          posEl.textContent =
            String(currentIndex(y) + 1).padStart(2, "0") +
            " / " +
            String(walk.stations.length).padStart(2, "0");
        }
        if (nameEl) nameEl.textContent = currentStation(y).name;
        if (lineEl) {
          var frac = Math.min(
            1,
            Math.max(0, (y - corridorStart) / Math.max(1, corridorEnd - corridorStart))
          );
          lineEl.style.width = (frac * 100).toFixed(2) + "%";
        }
      } else {
        document.body.classList.remove("walk-active");
        walk.stations.forEach(function (station) {
          station.progress = progressOf(station.el, false);
        });
      }

      walk.onProgress.forEach(function (fn) {
        fn();
      });
    }

    function currentIndex(y) {
      if (y < corridorStart || y > corridorEnd) return 0;
      var c = y - corridorStart - entryLen;
      var best = 0;
      for (var i = 0; i < segs.length; i++) {
        if (c >= segs[i].y0) {
          if (segs[i].dwell) {
            best = walk.stations.indexOf(segs[i].dwell);
          } else {
            var p = segs[i].p0 + (segs[i].p1 - segs[i].p0) * Math.min(1, Math.max(0, (c - segs[i].y0) / Math.max(1, segs[i].y1 - segs[i].y0)));
            for (var j = walk.stations.length - 1; j >= 0; j--) {
              var off = walk.stations[j].el.offsetLeft - (track.querySelector(".station-deck") || walk.stations[0].el).offsetLeft;
              if (p >= off - 1) {
                best = j;
                break;
              }
            }
          }
        }
      }
      return best;
    }

    function currentStation(y) {
      return walk.stations[currentIndex(y)];
    }

    window.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", apply);
    window.addEventListener("load", apply);
    apply();

    /* debug handle (harmless in production) */
    window.__walk = walk;
    window.__walkDebug = {
      corridorStart: function () { return corridorStart; },
      corridorEnd: function () { return corridorEnd; },
      entryLen: function () { return entryLen; },
      wrapAt: function () { return wrapAt; },
      segs: function () { return segs; },
      offsets: function () {
        var deckEl = track.querySelector(".station-deck");
        return walk.stations.map(function (s) {
          return { id: s.id, off: s.el.offsetLeft - (deckEl ? deckEl.offsetLeft : 0), w: s.el.offsetWidth };
        });
      },
    };

    /* station links in the exit wall; Arrival returns to the hero zone */
    document.addEventListener("click", function (event) {
      var link = event.target.closest("[data-walk-to]");
      if (!link) return;
      event.preventDefault();
      if (link.getAttribute("data-walk-to") === "home") {
        window.scrollTo({ top: 0, behavior: reduceMotion ? "auto" : "smooth" });
        return;
      }
      var station = walk.stations.find(function (s) {
        return s.id === link.getAttribute("data-walk-to");
      });
      if (!station) return;
      if (walk.horizontal) {
        window.scrollTo({ top: station.yCentered, behavior: reduceMotion ? "auto" : "smooth" });
      } else {
        station.el.scrollIntoView({ behavior: reduceMotion ? "auto" : "smooth" });
      }
    });
  }

  /* ------------------------------------------------------------------ */
  /* Event deck: a shallow 3D orbit; walking (and dwelling) spins it.    */
  /* ------------------------------------------------------------------ */

  function setupOrbit(orbit) {
    var stage = orbit.querySelector("[data-orbit-stage]");
    var cards = Array.prototype.slice.call(orbit.querySelectorAll("[data-orbit-card]"));
    var current = orbit.querySelector("[data-orbit-current]");
    var name = orbit.querySelector("[data-orbit-name]");
    var ticks = Array.prototype.slice.call(orbit.querySelectorAll("[data-orbit-go]"));
    var prev = orbit.querySelector("[data-orbit-prev]");
    var next = orbit.querySelector("[data-orbit-next]");

    if (!stage || cards.length < 2) return { setProgress: function () {} };

    var total = cards.length;
    var pos = 0;
    var frame = 0;
    var dragging = false;
    var startX = 0;
    var startPos = 0;
    var lastX = 0;
    var lastTime = 0;
    var velocity = 0;
    var dragged = 0;
    var suppressClick = false;
    var lastActive = -1;

    function wrap(offset) {
      var half = total / 2;
      return ((((offset + half) % total) + total) % total) - half;
    }

    function cardWidth() {
      return cards[0].getBoundingClientRect().width || 320;
    }

    function spread() {
      var width = cardWidth();
      var stageWidth = stage.clientWidth || window.innerWidth;
      /* the stage cap only binds on narrow screens; there it pushes the side
         cards out so they peek at the edges instead of piling onto the front */
      return Math.min(width * 0.94 + 30, stageWidth * 0.7);
    }

    function render() {
      var unit = spread();
      var width = cardWidth();
      var far = unit * 0.44;

      cards.forEach(function (card, index) {
        var offset = wrap(index - pos);
        var distance = Math.abs(offset);
        var sign = offset < 0 ? -1 : 1;
        var x;
        var z;
        var rotate;
        var scale;
        var opacity;

        if (distance <= 1) {
          x = offset * unit;
          z = -distance * (width * 0.52);
          rotate = -offset * 25;
          scale = 1 - distance * 0.17;
          opacity = 1 - distance * 0.24;
        } else {
          x = sign * (unit + (distance - 1) * far);
          z = -(width * 0.52) - (distance - 1) * (width * 0.42);
          rotate = -sign * (25 + (distance - 1) * 13);
          scale = 0.83 - (distance - 1) * 0.2;
          opacity = 0.76 - (distance - 1) * 0.34;
        }

        card.style.setProperty("--x", x.toFixed(1) + "px");
        card.style.setProperty("--z", z.toFixed(1) + "px");
        card.style.setProperty("--r", rotate.toFixed(2) + "deg");
        card.style.setProperty("--s", scale.toFixed(3));
        card.style.setProperty("--o", Math.max(0, opacity).toFixed(3));
        card.style.zIndex = String(40 - Math.round(distance * 9));
        card.classList.toggle("is-front", distance < 0.45);

        var link = card.querySelector("a");
        if (link) {
          if (distance > 2.5) link.setAttribute("tabindex", "-1");
          else link.removeAttribute("tabindex");
        }
      });

      var active = ((Math.round(pos) % total) + total) % total;
      if (active !== lastActive) {
        lastActive = active;
        if (current) current.textContent = String(active + 1).padStart(2, "0");
        if (name) name.textContent = cards[active].querySelector(".event-name").textContent;
        ticks.forEach(function (tick, index) {
          if (index === active) tick.setAttribute("aria-current", "true");
          else tick.removeAttribute("aria-current");
        });
      }
    }

    var orbitTween = null;

    function stopAnimation() {
      if (orbitTween) {
        orbitTween.kill();
        orbitTween = null;
      }
    }

    function animateTo(target) {
      stopAnimation();
      if (reduceMotion) {
        pos = target;
        render();
        return;
      }

      var distance = target - pos;
      var duration = Math.min(0.88, 0.38 + Math.abs(distance) * 0.17); /* seconds */

      orbitTween = gsap.to(
        { pos: pos },
        {
          pos: target,
          duration: duration,
          ease: "power3.out",
          onUpdate: function () {
            pos = this.targets()[0].pos;
            render();
          },
          onComplete: function () {
            pos = target;
            orbitTween = null;
            render();
          }
        }
      );
    }

    function goTo(index) {
      animateTo(pos + wrap(index - pos));
    }

    function stepBy(amount) {
      animateTo(Math.round(pos) + amount);
    }

    if (prev) {
      prev.addEventListener("click", function () {
        stepBy(-1);
      });
    }

    if (next) {
      next.addEventListener("click", function () {
        stepBy(1);
      });
    }

    ticks.forEach(function (tick, index) {
      tick.addEventListener("click", function () {
        goTo(index);
      });
    });

    stage.addEventListener("pointerdown", function (event) {
      if (event.button !== 0 && event.pointerType === "mouse") return;
      stopAnimation();
      dragging = true;
      startX = event.clientX;
      startPos = pos;
      lastX = event.clientX;
      lastTime = performance.now();
      velocity = 0;
      dragged = 0;
      if (stage.setPointerCapture) {
        try {
          stage.setPointerCapture(event.pointerId);
        } catch (error) {
          /* pointer capture is a nicety, not a requirement */
        }
      }
    });

    stage.addEventListener("pointermove", function (event) {
      if (!dragging) return;
      var delta = event.clientX - startX;
      dragged = Math.max(dragged, Math.abs(delta));
      var per = Math.max(150, cardWidth() * 0.78);
      pos = startPos - delta / per;

      var now = performance.now();
      var elapsed = now - lastTime;
      if (elapsed > 0) {
        velocity = (event.clientX - lastX) / elapsed;
      }
      lastX = event.clientX;
      lastTime = now;
      render();
    });

    function release() {
      if (!dragging) return;
      dragging = false;

      if (dragged > 6) {
        suppressClick = true;
        var per = Math.max(150, cardWidth() * 0.78);
        var momentum = Math.max(-2.2, Math.min(2.2, (-velocity * 190) / per));
        animateTo(Math.round(pos + momentum));
      } else {
        animateTo(Math.round(pos));
      }
    }

    stage.addEventListener("pointerup", release);
    stage.addEventListener("pointercancel", release);

    stage.addEventListener(
      "click",
      function (event) {
        var link = event.target.closest("a");
        if (!link) return;

        if (suppressClick) {
          event.preventDefault();
          suppressClick = false;
          return;
        }

        var card = link.closest("[data-orbit-card]");
        if (!card) return;
        var index = cards.indexOf(card);
        var offset = wrap(index - pos);
        if (Math.abs(offset) > 0.2) {
          event.preventDefault();
          goTo(index);
        }
      },
      true
    );

    orbit.addEventListener("keydown", function (event) {
      if (event.key === "ArrowLeft") {
        event.preventDefault();
        stepBy(-1);
      } else if (event.key === "ArrowRight") {
        event.preventDefault();
        stepBy(1);
      }
    });

    window.addEventListener("resize", render, { passive: true });
    render();

    return {
      setProgress: function (progress) {
        if (dragging) return;
        stopAnimation();
        pos = progress * (total - 1);
        render();
      },
    };
  }

  /* ------------------------------------------------------------------ */
  /* Roster wall: bento columns drift against each other as you pass.    */
  /* ------------------------------------------------------------------ */

  function setupBento(bento) {
    var columns = Array.prototype.slice.call(bento.querySelectorAll("[data-bento-col]"));
    var station = bento.closest(".station-roster");
    if (!columns.length || !station) return { setProgress: function () {}, layout: function () {} };

    var metrics = [];
    var ready = false;
    var quickTos = [];

    function measure() {
      metrics = columns.map(function (column) {
        return { height: column.offsetHeight, direction: column.dataset.dir === "-1" ? -1 : 1 };
      });
    }

    function layout() {
      columns.forEach(function (column) {
        column.style.marginTop = "";
        if (!walk.horizontal) {
          column.style.transform = "";
        }
      });
      measure();
      if (!walk.horizontal || reduceMotion) return;

      var available = station.clientHeight - 24;

      /* Per-column drift: each column travels exactly its own overflow,
         so every tile passes through the viewport once per dwell. */
      metrics.forEach(function (metric) {
        metric.amplitude = Math.max(0, (metric.height - available) / 2);
      });

      /* Create quickTo setters for each column (recreated on layout) */
      quickTos = columns.map(function (column) {
        return gsap.quickTo(column, "y", { duration: 0.15, ease: "power2.out" });
      });

      columns.forEach(function (column, index) {
        var offset = Math.round((available - metrics[index].height) / 2);
        column.style.marginTop = offset + "px";
      });
      ready = true;
    }

    function setProgress(progress) {
      if (!ready || reduceMotion || !quickTos.length) return;
      columns.forEach(function (column, index) {
        var shift = (progress - 0.5) * 2 * metrics[index].amplitude * metrics[index].direction;
        quickTos[index](shift);
      });
    }

    window.addEventListener("resize", layout, { passive: true });

    return {
      setProgress: setProgress,
      layout: layout,
    };
  }

  /* ------------------------------------------------------------------ */
  /* Member bios: click a portrait to read what they have to say.        */
  /* ------------------------------------------------------------------ */

  function setupBios() {
    var tiles = Array.prototype.slice.call(document.querySelectorAll("[data-member]"));
    if (!tiles.length) return;

    var flipState = null;
    var animating = false;

    function closeAll() {
      tiles.forEach(function (tile) {
        tile.classList.remove("is-open");
        tile.setAttribute("aria-expanded", "false");
      });
    }

    function toggle(tile) {
      var isOpen = tile.classList.contains("is-open");

      if (isOpen) {
        /* Closing: animate back to grid */
        if (flipState && window.gsap && gsap.Flip) {
          animating = true;
          var flip = gsap.Flip.from(flipState, {
            duration: 0.4,
            ease: "power2.inOut",
            onComplete: function () {
              animating = false;
              flipState = null;
            }
          });
        } else {
          closeAll();
        }
        return;
      }

      /* Opening: capture state, open, flip */
      if (window.gsap && gsap.Flip) {
        flipState = gsap.Flip.getState(tiles);
      }
      closeAll();
      tile.classList.add("is-open");
      tile.setAttribute("aria-expanded", "true");

      if (flipState && window.gsap && gsap.Flip) {
        animating = true;
        gsap.Flip.from(flipState, {
          duration: 0.5,
          ease: "power2.inOut",
          stagger: 0.04,
          onComplete: function () {
            animating = false;
            flipState = null;
          }
        });
      }
    }

    document.addEventListener("click", function (event) {
      if (animating) return;
      var tile = event.target.closest("[data-member]");
      if (!tile) {
        closeAll();
        return;
      }
      toggle(tile);
    });

    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape") {
        if (animating) return;
        closeAll();
        return;
      }
      if (event.key !== "Enter" && event.key !== " ") return;
      var tile = event.target.closest ? event.target.closest("[data-member]") : null;
      if (!tile) return;
      event.preventDefault();
      if (animating) return;
      toggle(tile);
    });
  }

  /* ------------------------------------------------------------------ */
  /* Ground: a canvas dot floor you disturb as you walk.                 */
  /* ------------------------------------------------------------------ */

  function setupGround() {
    var canvas = document.getElementById("ground");
    if (!canvas) return;
    var ctx = canvas.getContext("2d");
    if (!ctx) return;

    var spacing = 26;
    var margin = 44;
    var dpr = Math.min(2, window.devicePixelRatio || 1);
    var W = 0;
    var H = 0;
    var cols = 0;
    var rows = 0;
    var dots = [];
    var pointer = { x: -9999, y: -9999, active: false };
    var tint = STATION_TINTS[0].slice();
    var running = false;

    function resize() {
      W = window.innerWidth;
      H = window.innerHeight;
      canvas.width = W * dpr;
      canvas.height = H * dpr;
      canvas.style.width = W + "px";
      canvas.style.height = H + "px";
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      cols = Math.ceil((W + margin * 2) / spacing);
      rows = Math.ceil((H + margin * 2) / spacing);
      dots = [];
      for (var j = 0; j < rows; j++) {
        for (var i = 0; i < cols; i++) {
          dots.push({ i: i, j: j, ox: 0, oy: 0, vx: 0, vy: 0 });
        }
      }
      if (reduceMotion) drawStatic();
    }

    function dotScreen(dot) {
      var shift = walk.unwrapped * 0.15;
      if (walk.horizontal) {
        var spanX = W + margin * 2;
        var x = ((((dot.i * spacing - shift) % spanX) + spanX) % spanX) - margin;
        return { x: x, y: dot.j * spacing - margin };
      }
      var spanY = H + margin * 2;
      var y = ((((dot.j * spacing - shift) % spanY) + spanY) % spanY) - margin;
      return { x: dot.i * spacing - margin, y: y };
    }

    function physics(dot, sx, sy) {
      dot.vx += -dot.ox * 0.045;
      dot.vy += -dot.oy * 0.045;
      dot.vx *= 0.86;
      dot.vy *= 0.86;
      dot.ox += dot.vx;
      dot.oy += dot.vy;

      if (pointer.active) {
        var dx = sx - pointer.x;
        var dy = sy - pointer.y;
        var d2 = dx * dx + dy * dy;
        var r = 110;
        if (d2 < r * r && d2 > 0.01) {
          var d = Math.sqrt(d2);
          var force = (1 - d / r) * 3.2;
          dot.vx += (dx / d) * force;
          dot.vy += (dy / d) * force;
        }
      }
    }

    function updateTint() {
      /* sage at the hero zones, shifting through the corridor stations */
      var t;
      if (walk.horizontal) {
        t = Math.min(1, Math.max(0, (walk.scrollY - walk.corridorStart) / walk.corridorLen));
      } else {
        var docMax = document.documentElement.scrollHeight - window.innerHeight;
        t = docMax > 0 ? Math.min(1, Math.max(0, walk.scrollY / docMax)) : 0;
      }
      var g = t * (STATION_TINTS.length - 1);
      var i0 = Math.min(STATION_TINTS.length - 2, Math.floor(g));
      var f = g - i0;
      var from = STATION_TINTS[i0];
      var to = STATION_TINTS[i0 + 1];
      tint = [
        from[0] + (to[0] - from[0]) * f,
        from[1] + (to[1] - from[1]) * f,
        from[2] + (to[2] - from[2]) * f,
      ];
    }

    function draw() {
      ctx.clearRect(0, 0, W, H);
      var color = "rgba(" + Math.round(tint[0]) + "," + Math.round(tint[1]) + "," + Math.round(tint[2]) + ",0.5)";

      for (var k = 0; k < dots.length; k++) {
        var dot = dots[k];
        var s = dotScreen(dot);
        physics(dot, s.x, s.y);
        var x = s.x + dot.ox;
        var y = s.y + dot.oy;

        ctx.fillStyle = color;
        ctx.beginPath();
        ctx.arc(x, y, 1.2, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    function drawStatic() {
      ctx.clearRect(0, 0, W, H);
      ctx.fillStyle = "rgba(140, 164, 155, 0.5)";
      for (var j = 0; j < rows; j++) {
        for (var i = 0; i < cols; i++) {
          ctx.beginPath();
          ctx.arc(i * spacing - margin, j * spacing - margin, 1.2, 0, Math.PI * 2);
          ctx.fill();
        }
      }
    }

    function loop() {
      if (!document.documentElement.classList.contains("intro-pending")) {
        walk.vel *= 0.82; /* decay between scroll events */
        updateTint();
        draw();
      }
      if (running) requestAnimationFrame(loop);
    }

    window.addEventListener("resize", resize);
    window.addEventListener(
      "pointermove",
      function (event) {
        pointer.x = event.clientX;
        pointer.y = event.clientY;
        pointer.active = true;
      },
      { passive: true }
    );
    window.addEventListener("pointerleave", function () {
      pointer.active = false;
    });

    resize();
    if (reduceMotion) return;

    running = true;
    requestAnimationFrame(loop);
  }

  /* ------------------------------------------------------------------ */
  /* Boot                                                               */
  /* ------------------------------------------------------------------ */

  var booted = false;

  function bootSite() {
    if (booted) return;
    var track = document.getElementById("track");
    if (!track) return;
    /* wait for the full corridor: all five stations must exist */
    if (track.querySelectorAll(".station").length < 5) return;
    booted = true;

    setupCorridor();
    setupBios();

    var orbitEl = document.querySelector("[data-orbit]");
    var deckStation = orbitEl ? orbitEl.closest(".station") : null;
    var deck = orbitEl ? setupOrbit(orbitEl) : null;

    if (deck && deckStation) {
      walk.onProgress.push(function () {
        var station = walk.stations.find(function (s) {
          return s.el === deckStation;
        });
        if (station) deck.setProgress(station.progress);
      });
    }

    var bentoEl = document.querySelector("[data-bento]");
    if (bentoEl) {
      var roster = setupBento(bentoEl);
      var rosterStation = bentoEl.closest(".station");
      walk.onProgress.push(function () {
        var station = walk.stations.find(function (s) {
          return s.el === rosterStation;
        });
        if (station) roster.setProgress(station.progress);
      });
      roster.layout();
      window.addEventListener("load", function () {
        roster.layout();
      });
    }

    setupGround();
  }

  function watchForSite() {
    bootSite();
    if (booted) return;
    var observer = new MutationObserver(bootSite);
    observer.observe(document.body, { childList: true, subtree: true });
    window.setTimeout(function () {
      observer.disconnect();
    }, 20000);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", function () {
      runIntro();
      watchForSite();
    });
  } else {
    runIntro();
    watchForSite();
  }
})();
