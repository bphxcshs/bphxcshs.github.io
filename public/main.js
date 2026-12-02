/* BASIS Phoenix CSHS — opening sequence, event deck, member columns. */
(function () {
  "use strict";

  var reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  /* ------------------------------------------------------------------ */
  /* Opening sequence: the chapter name in 38 languages, accelerating.  */
  /* ------------------------------------------------------------------ */

  function runIntro() {
    var intro = document.getElementById("intro");
    var dataEl = document.getElementById("intro-data");
    var codeEl = document.getElementById("intro-code");
    var root = document.documentElement;
    var finished = false;
    var timers = [];

    function clearTimers() {
      timers.forEach(clearTimeout);
      timers = [];
    }

    function finish() {
      if (finished) return;
      finished = true;
      clearTimers();
      if (window.__introFallback) {
        clearTimeout(window.__introFallback);
        window.__introFallback = null;
      }

      intro.classList.add("is-leaving");
      root.classList.remove("intro-pending");
      root.classList.add("intro-done");
      var remove = setTimeout(function () {
        if (intro.parentNode) intro.parentNode.removeChild(intro);
      }, 1100);
      timers.push(remove);
    }

    if (!intro || !dataEl || !codeEl) {
      if (intro) finish();
      else {
        root.classList.remove("intro-pending");
        root.classList.add("intro-done");
      }
      return;
    }

    if (reduceMotion) {
      finish();
      return;
    }

    intro.addEventListener("pointerdown", finish);
    intro.addEventListener("keydown", finish);

    var items;
    try {
      items = JSON.parse(dataEl.textContent);
    } catch (error) {
      finish();
      return;
    }
    if (!items.length) {
      finish();
      return;
    }

    var index = 0;

    function print() {
      if (finished) return;
      var item = items[index];
      codeEl.textContent = item.code;

      index += 1;
      if (index >= items.length) {
        finish();
        return;
      }

      var progress = index / (items.length - 1);
      var wait = 26 + 140 * Math.pow(1 - progress, 2.2);
      timers.push(setTimeout(print, wait));
    }

    timers.push(setTimeout(print, 260));
  }

  /* ------------------------------------------------------------------ */
  /* Event deck: a shallow 3D orbit around the front card.              */
  /* ------------------------------------------------------------------ */

  function setupOrbit(orbit) {
    var stage = orbit.querySelector("[data-orbit-stage]");
    var cards = Array.prototype.slice.call(orbit.querySelectorAll("[data-orbit-card]"));
    var current = orbit.querySelector("[data-orbit-current]");
    var name = orbit.querySelector("[data-orbit-name]");
    var ticks = Array.prototype.slice.call(orbit.querySelectorAll("[data-orbit-go]"));
    var prev = orbit.querySelector("[data-orbit-prev]");
    var next = orbit.querySelector("[data-orbit-next]");

    if (!stage || cards.length < 2) return;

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
    var visible = false;
    var lastActive = -1;

    var section = orbit.closest(".events");
    var pinned = false;

    function setPinHeight() {
      if (!pinned) return;
      var stepVh = window.innerWidth < 760 ? 55 : 78;
      section.style.setProperty(
        "--pin-h",
        "calc(100vh + " + (total - 1) * stepVh + "vh)"
      );
    }

    function enablePin() {
      if (!section || reduceMotion || pinned) return;
      pinned = true;
      section.classList.add("is-pinned");
      setPinHeight();
    }

    function updateFromScroll() {
      if (!pinned) return;
      var rect = section.getBoundingClientRect();
      if (rect.bottom < -40 || rect.top > window.innerHeight + 40) return;
      var span = rect.height - window.innerHeight;
      var progress = Math.min(1, Math.max(0, span > 0 ? -rect.top / span : 0));
      stopAnimation();
      pos = progress * (total - 1);
      render();
    }

    window.addEventListener("scroll", updateFromScroll, { passive: true });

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
      return Math.min(width * 0.94 + 30, stageWidth * 0.42);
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

    function stopAnimation() {
      if (frame) cancelAnimationFrame(frame);
      frame = 0;
    }

    function animateTo(target) {
      stopAnimation();
      if (reduceMotion) {
        pos = target;
        render();
        return;
      }

      var from = pos;
      var distance = target - from;
      var duration = Math.min(880, 380 + Math.abs(distance) * 170);
      var started = performance.now();

      function step(now) {
        var progress = Math.min(1, (now - started) / duration);
        var eased = 1 - Math.pow(1 - progress, 3);
        pos = from + distance * eased;
        render();
        if (progress < 1) {
          frame = requestAnimationFrame(step);
        } else {
          pos = target;
          frame = 0;
          render();
        }
      }

      frame = requestAnimationFrame(step);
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
      orbit.classList.add("is-dragging");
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
      orbit.classList.remove("is-dragging");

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
    stage.addEventListener("pointerleave", function (event) {
      if (dragging && event.pointerType === "mouse" && event.buttons === 0) release();
    });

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

    if ("IntersectionObserver" in window) {
      var observer = new IntersectionObserver(
        function (entries) {
          visible = entries[0].isIntersecting;
        },
        { threshold: 0.12 }
      );
      observer.observe(orbit);
    }

    if (!reduceMotion && !pinned) {
      setInterval(function () {
        if (
          !visible ||
          dragging ||
          document.hidden ||
          orbit.matches(":hover") ||
          orbit.contains(document.activeElement)
        ) {
          return;
        }
        stepBy(1);
      }, 7200);
    }

    window.addEventListener(
      "resize",
      function () {
        setPinHeight();
        updateFromScroll();
        render();
      },
      { passive: true }
    );
    enablePin();
    updateFromScroll();
    render();
  }

  /* ------------------------------------------------------------------ */
  /* Member columns: alternate directions as the section passes through. */
  /* ------------------------------------------------------------------ */

  function setupBento(bento) {
    var columns = Array.prototype.slice.call(bento.querySelectorAll("[data-bento-col]"));
    var section = bento.closest(".members");
    var pin = section ? section.querySelector(".members-pin") : null;
    if (!columns.length || !section || !pin) return;

    var pinned = false;
    var metrics = [];
    var amplitude = 280;
    var fadeStart = 0.72;

    function measure() {
      metrics = columns.map(function (column) {
        return { height: column.offsetHeight, direction: column.dataset.dir === "-1" ? -1 : 1 };
      });
    }

    function layoutPinned() {
      columns.forEach(function (column) {
        column.style.marginTop = "";
      });
      measure();

      var head = pin.querySelector(".wrap");
      var available = pin.clientHeight - head.offsetHeight - 12;
      var slack = Math.min.apply(
        null,
        metrics.map(function (metric) {
          return metric.height - available;
        })
      );
      amplitude = Math.max(140, Math.min(340, slack / 2));

      columns.forEach(function (column, index) {
        var offset = Math.round((available - metrics[index].height) / 2);
        column.style.marginTop = offset + "px";
      });
    }

    function setPinHeight() {
      var stepVh = window.innerWidth < 760 ? 140 : 200;
      var handoffVh = Math.round(stepVh * 0.3);
      section.style.setProperty("--pin-h", "calc(100vh + " + stepVh + "vh)");
      section.style.setProperty("--handoff", handoffVh + "vh");
    }

    function enablePin() {
      if (reduceMotion || pinned || window.innerWidth < 760) return;
      pinned = true;
      section.classList.add("is-pinned");
      setPinHeight();
      layoutPinned();
    }

    function updateFromScroll() {
      if (!pinned) {
        columns.forEach(function (column) {
          column.style.transform = "";
        });
        return;
      }

      var rect = section.getBoundingClientRect();
      var span = rect.height - window.innerHeight;
      var progress = Math.min(1, Math.max(0, span > 0 ? -rect.top / span : 0));

      if (progress >= fadeStart) {
        var tail = (progress - fadeStart) / (1 - fadeStart);
        pin.style.opacity = (1 - tail).toFixed(3);
        pin.classList.add("is-fading");
      } else {
        pin.style.opacity = "1";
        pin.classList.remove("is-fading");
      }

      columns.forEach(function (column, index) {
        var shift = (progress - 0.5) * 2 * amplitude * metrics[index].direction;
        column.style.transform = "translate3d(0, " + shift.toFixed(1) + "px, 0)";
      });
    }

    window.addEventListener(
      "scroll",
      function () {
        updateFromScroll();
      },
      { passive: true }
    );

    window.addEventListener(
      "resize",
      function () {
        if (pinned) {
          setPinHeight();
          layoutPinned();
        }
        updateFromScroll();
      },
      { passive: true }
    );

    enablePin();
    updateFromScroll();
  }

  /* ------------------------------------------------------------------ */
  /* Member bios: click a portrait to read what they have to say.        */
  /* ------------------------------------------------------------------ */

  function setupBios() {
    var tiles = Array.prototype.slice.call(document.querySelectorAll("[data-member]"));
    if (!tiles.length) return;

    function closeAll() {
      tiles.forEach(function (tile) {
        tile.classList.remove("is-open");
        tile.setAttribute("aria-expanded", "false");
      });
    }

    function toggle(tile) {
      var isOpen = tile.classList.contains("is-open");
      closeAll();
      if (!isOpen) {
        tile.classList.add("is-open");
        tile.setAttribute("aria-expanded", "true");
      }
    }

    document.addEventListener("click", function (event) {
      var tile = event.target.closest("[data-member]");
      if (!tile) {
        closeAll();
        return;
      }
      toggle(tile);
    });

    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape") {
        closeAll();
        return;
      }
      if (event.key !== "Enter" && event.key !== " ") return;
      var tile = event.target.closest ? event.target.closest("[data-member]") : null;
      if (!tile) return;
      event.preventDefault();
      toggle(tile);
    });
  }

  /* ------------------------------------------------------------------ */
  /* Boot                                                               */
  /* ------------------------------------------------------------------ */

  var booted = false;

  function bootSite() {
    if (booted) return;
    var orbit = document.querySelector("[data-orbit]");
    if (!orbit) return;
    booted = true;
    setupOrbit(orbit);

    var bento = document.querySelector("[data-bento]");
    if (bento) setupBento(bento);
    setupBios();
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
