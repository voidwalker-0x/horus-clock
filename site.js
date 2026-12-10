(() => {
  const i18n = window.HORUS_SITE_I18N || {
    t: k => k,
    pack: () => ({ locale: 'en-US', cities: {} }),
    lang: () => 'en'
  };

  // ================= 1. HERO HORUS APP TIMER REPLICA =================
  const CIRC = 2 * Math.PI * 96;
  const timerCard = document.getElementById('hero-timer-card');
  const arc = document.getElementById('hero-arc');
  const tip = document.getElementById('hero-tip');
  const display = document.getElementById('hero-display');
  const caption = document.getElementById('hero-caption');
  const toggleBtn = document.getElementById('hero-toggle');
  const resetBtn = document.getElementById('hero-reset');
  const statusEl = document.getElementById('hero-status');
  const floatBtn = document.getElementById('hero-float-toggle');
  const ticksGroup = document.getElementById('hero-ticks');

  function buildTicks(g) {
    if (!g) return [];
    let html = '';
    for (let i = 0; i < 60; i++) {
      const angle = i * 6;
      const isMajor = i % 5 === 0;
      const isTop = i === 0;
      const y1 = isMajor ? 16 : 19;
      const y2 = 24;
      const width = isTop ? 2.6 : (isMajor ? 1.8 : 1.1);
      html += `<line x1="130" y1="${y1}" x2="130" y2="${y2}" stroke="var(--ui-tick)" stroke-width="${width}" stroke-linecap="round" transform="rotate(${angle} 130 130)"/>`;
    }
    g.innerHTML = html;
    return Array.from(g.querySelectorAll('line'));
  }

  const heroTickLines = buildTicks(ticksGroup);

  if (arc && tip && display) {
    let totalMs = 300000;
    let remMs = 285000;
    let presetSec = 300;
    let running = true;
    let isCompactDemo = false;

    function formatTimerClock(ms) {
      const s = Math.max(0, Math.ceil(ms / 1000));
      if (s <= 3600) {
        const m = Math.floor(s / 60);
        const rem = s % 60;
        const pad = n => String(n).padStart(2, '0'); // taste-skill-ignore
        return `${pad(m)}:${pad(rem)}`;
      }
      const h = Math.floor(s / 3600);
      const m = Math.floor((s % 3600) / 60);
      const rem = s % 60;
      const pad = n => String(n).padStart(2, '0'); // taste-skill-ignore
      return `${pad(h)}:${pad(m)}:${pad(rem)}`;
    }

    function renderTimer() {
      const progress = totalMs > 0 ? 1 - (remMs / totalMs) : 0;
      const str = formatTimerClock(remMs);
      display.classList.toggle('has-hours', str.length > 5);
      display.textContent = str;

      arc.setAttribute('stroke-dashoffset', (CIRC * (1 - progress)).toFixed(2));
      tip.setAttribute('transform', `rotate(${(progress * 360).toFixed(2)} 130 130)`);

      const litCount = Math.round(progress * 60);
      for (let i = 0; i < heroTickLines.length; i++) {
        heroTickLines[i].setAttribute('stroke', (i === 0 || i <= litCount) ? 'var(--ui-tick-lit)' : 'var(--ui-tick)');
      }

      caption.textContent = i18n.t('timerLabelMin', { m: Math.round(presetSec / 60) });
      toggleBtn.textContent = running ? i18n.t('timerPause') : i18n.t('timerStart');
      statusEl.textContent = running
        ? i18n.t('timerRunning')
        : (remMs <= 0 ? i18n.t('timerDone') : (remMs < totalMs ? i18n.t('timerPaused') : i18n.t('timerReady')));
      if (floatBtn) {
        floatBtn.textContent = isCompactDemo ? i18n.t('timerExpand') : i18n.t('timerFloat');
      }
    }

    let last = performance.now();
    function tick(now) {
      const dt = Math.min(200, now - last);
      last = now;
      if (running && remMs > 0) {
        remMs = Math.max(0, remMs - dt);
        if (remMs === 0) running = false;
        renderTimer();
      }
      requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);

    toggleBtn.addEventListener('click', () => {
      if (remMs <= 0) remMs = totalMs;
      running = !running;
      renderTimer();
    });

    resetBtn.addEventListener('click', () => {
      running = false;
      remMs = totalMs;
      renderTimer();
    });

    if (floatBtn && timerCard) {
      floatBtn.addEventListener('click', () => {
        isCompactDemo = !isCompactDemo;
        timerCard.classList.toggle('compact-demo', isCompactDemo);
        renderTimer();
      });
    }

    document.querySelectorAll('[data-hero-preset]').forEach(btn => {
      btn.addEventListener('click', () => {
        const sec = Number(btn.dataset.heroPreset);
        presetSec = sec;
        totalMs = sec * 1000;
        remMs = totalMs;
        running = true;
        document.querySelectorAll('[data-hero-preset]').forEach(b => {
          b.setAttribute('data-active', b === btn ? 'true' : 'false');
        });
        renderTimer();
      });
    });

    window.addEventListener('horus:langchange', renderTimer);
    renderTimer();
  }

  // ================= 2. LIVE SOLAR WORLD CLOCK =================
  const worldCanvas = document.getElementById('site-world-canvas');
  const worldRowsEl = document.getElementById('site-world-rows');
  const worldSlider = document.getElementById('site-world-slider');
  const worldOffsetReadout = document.getElementById('site-world-offset');

  if (worldCanvas && worldRowsEl) {
    const MAP_LAT_MAX = 85.0;
    const MAP_LAT_MIN = -58.0;
    const MAP_LAT_SPAN = MAP_LAT_MAX - MAP_LAT_MIN;
    let compareShiftHours = 0;

    const WORLD_CITIES = [
      { id: 'new_york', tz: 'America/New_York', offset: -300, lat: 40.71, lon: -74.01, local: true },
      { id: 'sao_paulo', tz: 'America/Sao_Paulo', offset: -180, lat: -23.55, lon: -46.63, local: false },
      { id: 'london', tz: 'Europe/London', offset: 0, lat: 51.51, lon: -0.13, local: false },
      { id: 'madrid', tz: 'Europe/Madrid', offset: 60, lat: 40.42, lon: -3.70, local: false },
      { id: 'paris', tz: 'Europe/Paris', offset: 60, lat: 48.86, lon: 2.35, local: false },
      { id: 'dubai', tz: 'Asia/Dubai', offset: 240, lat: 25.20, lon: 55.27, local: false },
      { id: 'tokyo', tz: 'Asia/Tokyo', offset: 540, lat: 35.68, lon: 139.69, local: false }
    ];

    const worldImg = new Image();
    worldImg.onload = () => drawSiteWorldMap();
    worldImg.src = 'assets/world_map.png';

    function smoothstep(edge0, edge1, x) {
      const r = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
      return r * r * (3 - 2 * r);
    }

    function cityName(c) {
      const p = i18n.pack();
      const short = (p.cities && p.cities[c.id]) || c.id;
      return { short, display: c.local ? i18n.t('localTimeCity', { city: short }) : short };
    }

    function orderedCities() {
      const lang = i18n.lang();
      const primaryId = lang === 'pt-BR' ? 'sao_paulo' : (lang === 'es' ? 'madrid' : (lang === 'fr' ? 'paris' : 'new_york'));
      return WORLD_CITIES
        .filter(c => {
          if (primaryId === 'madrid' || primaryId === 'paris') {
            return c.id === primaryId || (c.id !== 'madrid' && c.id !== 'paris' && c.id !== 'london');
          }
          return c.id !== 'madrid' && c.id !== 'paris';
        })
        .map(c => ({ ...c, local: c.id === primaryId }))
        .sort((a, b) => (a.local === b.local ? 0 : a.local ? -1 : 1));
    }

    function drawTeardropPin(ctx, tipX, tipY, fill, innerDot) {
      const r = 5;
      const cy = tipY - 11;
      ctx.beginPath();
      ctx.arc(tipX, cy, r, Math.PI * 0.8, Math.PI * 0.2, false);
      ctx.quadraticCurveTo(tipX + r * 0.55, tipY - 4, tipX, tipY);
      ctx.quadraticCurveTo(tipX - r * 0.55, tipY - 4, tipX - r * Math.cos(Math.PI * 0.2), cy + r * Math.sin(Math.PI * 0.2));
      ctx.closePath();
      ctx.fillStyle = fill;
      ctx.fill();

      ctx.beginPath();
      ctx.arc(tipX, cy, 2, 0, Math.PI * 2);
      ctx.fillStyle = innerDot;
      ctx.fill();
    }

    function drawSiteWorldMap() {
      const w = Math.max(320, worldCanvas.clientWidth || 900);
      const aspect = 2560 / 1036;
      const h = Math.max(200, Math.min(340, Math.round(w / aspect)));
      const dpr = window.devicePixelRatio || 1;
      worldCanvas.style.height = `${h}px`;
      worldCanvas.width = Math.round(w * dpr);
      worldCanvas.height = Math.round(h * dpr);

      const ctx = worldCanvas.getContext('2d');
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);

      let drawW = w;
      let drawH = drawW / aspect;
      if (drawH > h) {
        drawH = h;
        drawW = drawH * aspect;
      }
      const drawX = (w - drawW) / 2;
      const drawY = (h - drawH) / 2;

      if (worldImg.complete && worldImg.naturalWidth > 0) {
        const off = document.createElement('canvas');
        off.width = Math.max(1, Math.round(drawW * dpr));
        off.height = Math.max(1, Math.round(drawH * dpr));
        const octx = off.getContext('2d');
        octx.drawImage(worldImg, 0, 0, off.width, off.height);
        octx.globalCompositeOperation = 'source-in';
        octx.fillStyle = '#5E574F';
        octx.fillRect(0, 0, off.width, off.height);
        ctx.drawImage(off, drawX, drawY, drawW, drawH);
      }

      const lmW = 280;
      const lmH = 114;
      const lmCanvas = document.createElement('canvas');
      lmCanvas.width = lmW;
      lmCanvas.height = lmH;
      const lmCtx = lmCanvas.getContext('2d');
      const imgData = lmCtx.createImageData(lmW, lmH);
      const data = imgData.data;

      const baseNow = new Date(Date.now() + compareShiftHours * 3600000);
      const utcHour = baseNow.getUTCHours() + baseNow.getUTCMinutes() / 60;
      const sunRad = ((12 - utcHour) * 15 * Math.PI) / 180;
      const declRad = (15 * Math.PI) / 180;

      for (let py = 0; py < lmH; py++) {
        const yNorm = py / (lmH - 1);
        const latRad = ((MAP_LAT_MAX - yNorm * MAP_LAT_SPAN) * Math.PI) / 180;
        const sinLat = Math.sin(latRad);
        const cosLat = Math.cos(latRad);
        const vFade = smoothstep(0.0, 0.08, yNorm) * smoothstep(1.0, 0.84, yNorm);

        for (let px = 0; px < lmW; px++) {
          const xNorm = px / (lmW - 1);
          const lonRad = ((xNorm * 360 - 180) * Math.PI) / 180;
          const cosZ = sinLat * Math.sin(declRad) + cosLat * Math.cos(declRad) * Math.cos(lonRad - sunRad);
          const hFade = smoothstep(0.0, 0.06, xNorm) * smoothstep(1.0, 0.94, xNorm);
          const feather = vFade * hFade;

          const nightMix = 1 - smoothstep(-0.18, 0.22, cosZ);
          const dayGlow = smoothstep(0.25, 0.95, cosZ);
          const idx = (py * lmW + px) * 4;

          if (nightMix >= dayGlow) {
            data[idx] = 11; data[idx + 1] = 10; data[idx + 2] = 9;
            data[idx + 3] = Math.round(nightMix * feather * 0.62 * 255);
          } else {
            data[idx] = 255; data[idx + 1] = 210; data[idx + 2] = 155;
            data[idx + 3] = Math.round(dayGlow * feather * 0.11 * 255);
          }
        }
      }
      lmCtx.putImageData(imgData, 0, 0);
      ctx.drawImage(lmCanvas, drawX, drawY, drawW, drawH);

      orderedCities().forEach(c => {
        const clampedLat = Math.max(MAP_LAT_MIN, Math.min(MAP_LAT_MAX, c.lat));
        const cx = drawX + ((c.lon + 180) / 360) * drawW;
        const cy = drawY + ((MAP_LAT_MAX - clampedLat) / MAP_LAT_SPAN) * drawH;
        const pinFill = c.local ? '#EFEFEF' : '#EA580C';
        const dotFill = c.local ? '#EA580C' : '#FFFFFF';
        drawTeardropPin(ctx, cx, cy, pinFill, dotFill);

        ctx.font = '600 12px Hanken Grotesk, Segoe UI, sans-serif';
        ctx.textAlign = 'center';
        ctx.fillStyle = '#EFEFEF';
        const labelX = Math.max(40, Math.min(w - 40, cx));
        const labelY = cy > 30 ? cy - 20 : cy + 14;
        ctx.fillText(cityName(c).short, labelX, labelY);
      });
    }

    function renderWorldRows() {
      const loc = i18n.pack().locale || 'en-US';
      const base = new Date(Date.now() + compareShiftHours * 3600000);
      const list = orderedCities();
      const localOffsetH = Math.round(list[0].offset / 60);

      worldRowsEl.innerHTML = list.slice(0, 4).map(c => {
        const timeStr = new Intl.DateTimeFormat(loc, { timeZone: c.tz, hour: '2-digit', minute: '2-digit', hour12: false }).format(base);
        const diff = Math.round(c.offset / 60) - localOffsetH;
        const diffStr = c.local ? '' : `${diff >= 0 ? '+' + diff : diff} ${Math.abs(diff) === 1 ? i18n.t('worldHourOne') : i18n.t('worldHourMany')}`;
        const label = cityName(c).display;
        return `
          <div class="ui-world-row">
            <span class="ui-world-city">${label}</span>
            <span class="ui-world-time-wrap">
              ${diffStr ? `<span class="ui-world-diff">${diffStr}</span>` : ''}
              <span class="font-clock ui-world-time">${timeStr}</span>
            </span>
          </div>
        `;
      }).join('');
    }

    if (worldSlider && worldOffsetReadout) {
      worldSlider.addEventListener('input', e => {
        compareShiftHours = Number(e.target.value);
        worldOffsetReadout.textContent = `${compareShiftHours >= 0 ? '+' : ''}${compareShiftHours}h`;
        drawSiteWorldMap();
        renderWorldRows();
      });
    }

    window.addEventListener('resize', drawSiteWorldMap);
    window.addEventListener('horus:langchange', () => {
      drawSiteWorldMap();
      renderWorldRows();
    });

    drawSiteWorldMap();
    renderWorldRows();
  }

  // ================= 3. FOCUS & AMBIENT INTERACTIVE DEMO + AUDIO =================
  let siteGoalDone = 45;
  let siteGoalTarget = 120;
  let siteAmbientActive = null;

  const AMBIENT_TRACKS = {
    rain: 'assets/audio/rain.mp3',
    brown: 'assets/audio/brown_noise.mp3',
    fireplace: 'assets/audio/fireplace.mp3'
  };
  let ambientAudio = null;

  const goalText = document.getElementById('site-goal-text');
  const goalBar = document.getElementById('site-goal-bar');
  const ambientStatus = document.getElementById('site-ambient-status');

  function updateAmbientButtonsUI() {
    document.querySelectorAll('[data-site-ambient]').forEach(b => {
      const active = b.dataset.siteAmbient === siteAmbientActive;
      b.setAttribute('data-active', active ? 'true' : 'false');
      b.setAttribute('aria-pressed', active ? 'true' : 'false');
    });
  }

  function stopAmbientSample() {
    if (!ambientAudio) return;
    ambientAudio.pause();
    ambientAudio.currentTime = 0;
  }

  function playAmbientSample(id) {
    const src = AMBIENT_TRACKS[id];
    if (!src) return;
    if (!ambientAudio) {
      ambientAudio = new Audio();
      ambientAudio.loop = true;
      ambientAudio.volume = 0.55;
    }
    if (!ambientAudio.src.endsWith(src)) {
      ambientAudio.src = src;
    }
    ambientAudio.currentTime = 0;
    const playPromise = ambientAudio.play();
    if (playPromise && typeof playPromise.catch === 'function') {
      playPromise.catch(err => {
        console.warn('[Horus site] Ambient audio preview failed for', id, err);
        siteAmbientActive = null;
        updateAmbientButtonsUI();
        renderFocusDemo();
      });
    }
  }

  function renderFocusDemo() {
    if (goalText && goalBar) {
      const pct = Math.min(100, Math.round((siteGoalDone / siteGoalTarget) * 100));
      goalText.textContent = `${siteGoalDone} / ${siteGoalTarget} min`;
      goalBar.style.width = `${pct}%`;
    }
    if (ambientStatus) {
      if (!siteAmbientActive) {
        ambientStatus.textContent = i18n.t('focusMockOff');
      } else {
        const key = siteAmbientActive === 'rain' ? 'ambientRain' : (siteAmbientActive === 'brown' ? 'ambientBrown' : 'ambientFireplace');
        ambientStatus.textContent = i18n.t('focusMockPlaying', { name: i18n.t(key) });
      }
    }
  }

  const decBtn = document.getElementById('site-goal-dec');
  const incBtn = document.getElementById('site-goal-inc');
  const rstBtn = document.getElementById('site-goal-reset');
  if (decBtn) decBtn.addEventListener('click', () => { siteGoalTarget = Math.max(30, siteGoalTarget - 15); renderFocusDemo(); });
  if (incBtn) incBtn.addEventListener('click', () => { siteGoalTarget = Math.min(360, siteGoalTarget + 15); renderFocusDemo(); });
  if (rstBtn) rstBtn.addEventListener('click', () => { siteGoalDone = siteGoalDone === 0 ? 45 : 0; renderFocusDemo(); });

  document.querySelectorAll('[data-site-ambient]').forEach(btn => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.siteAmbient;
      if (siteAmbientActive === id) {
        siteAmbientActive = null;
        stopAmbientSample();
      } else {
        siteAmbientActive = id;
        playAmbientSample(id);
      }
      updateAmbientButtonsUI();
      renderFocusDemo();
    });
  });

  window.addEventListener('horus:langchange', renderFocusDemo);
  updateAmbientButtonsUI();
  renderFocusDemo();

  // ================= 4. LATEST RELEASE METADATA SYNC =================
  function syncLatestRelease() {
    const CACHE_KEY = 'horus_latest_release_v1';
    const CACHE_TTL_MS = 30 * 60 * 1000;
    const ALLOWED_PREFIX = 'https://github.com/voidwalker-0x/horus-clock/releases/download/';

    function applyPayload(data) {
      if (!data || !Number.isFinite(data.sizeBytes) || data.sizeBytes <= 0 || !data.installerName) return;
      if (typeof i18n.setReleaseMeta === 'function') {
        i18n.setReleaseMeta({ sizeBytes: data.sizeBytes, installerName: data.installerName });
      }
      if (typeof data.downloadUrl === 'string' && data.downloadUrl.startsWith(ALLOWED_PREFIX)) {
        document.querySelectorAll('.btn-primary[href*="/releases/latest"]').forEach(link => {
          link.setAttribute('href', data.downloadUrl);
        });
      }
    }

    try {
      const cachedRaw = sessionStorage.getItem(CACHE_KEY);
      if (cachedRaw) {
        const cached = JSON.parse(cachedRaw);
        if (cached && typeof cached.ts === 'number' && (Date.now() - cached.ts) < CACHE_TTL_MS) {
          applyPayload(cached);
          return;
        }
      }
    } catch (_) {}

    if (typeof fetch !== 'function' || document.location.protocol === 'file:') return;

    const controller = typeof AbortController === 'function' ? new AbortController() : null;
    const timeoutId = controller ? setTimeout(() => controller.abort(), 6000) : null;

    fetch('https://api.github.com/repos/voidwalker-0x/horus-clock/releases/latest', {
      headers: { Accept: 'application/vnd.github+json' },
      signal: controller ? controller.signal : undefined
    })
      .then(res => {
        if (!res.ok) return null;
        return res.json();
      })
      .then(release => {
        if (!release || !Array.isArray(release.assets)) return;
        const asset = release.assets.find(a => /^HorusSetup-.*\.exe$/i.test(String(a.name || '')))
          || release.assets.find(a => /\.exe$/i.test(String(a.name || '')));
        if (!asset || !Number.isFinite(asset.size) || asset.size <= 0 || !asset.name) return;

        const payload = {
          ts: Date.now(),
          sizeBytes: asset.size,
          installerName: String(asset.name),
          downloadUrl: typeof asset.browser_download_url === 'string' ? asset.browser_download_url : ''
        };
        try {
          sessionStorage.setItem(CACHE_KEY, JSON.stringify(payload));
        } catch (_) {}
        applyPayload(payload);
      })
      .catch(err => {
        if (err && err.name !== 'AbortError') {
          console.warn('[Horus site] Skipping GitHub release metadata sync:', err.message || err);
        }
      })
      .finally(() => {
        if (timeoutId) clearTimeout(timeoutId);
      });
  }

  syncLatestRelease();

  // ================= 5. SCROLL REVEAL MOTION LAYER =================
  const reveals = document.querySelectorAll('.reveal, .shutter-target');
  if ('IntersectionObserver' in window) {
    const observer = new IntersectionObserver(
      entries => {
        entries.forEach(entry => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.01 }
    );
    reveals.forEach(el => observer.observe(el));
  } else {
    reveals.forEach(el => el.classList.add('is-visible'));
  }
})();
