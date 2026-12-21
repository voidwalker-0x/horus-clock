(() => {
  const CIRC = 2 * Math.PI * 96; // 603.1858
  const MAX_SW_MS = (99 * 3600 + 59 * 60 + 59) * 1000 + 990;
  const MAX_SAVED_TIMERS = 20;
  const MAX_FOCUS_TASKS = 30;
  const MAX_ALARMS = 30;
  const MAX_WORLD_CITIES = 12;
  const MAX_SW_LAPS = 200;
  const CHIME_IDS = [
    'chimes', 'marimba', 'chords', 'tap', 'jingle',
    'transition', 'descending', 'bounce', 'echo', 'ascending'
  ];

  const CITY_CATALOG = [
    { id: 'new_york', name: 'Local time (New York)', short: 'New York', tz: 'America/New_York', offset_minutes: -300, lat: 40.71, lon: -74.01, local: true },
    { id: 'sao_paulo', name: 'São Paulo', short: 'São Paulo', tz: 'America/Sao_Paulo', offset_minutes: -180, lat: -23.55, lon: -46.63, local: false },
    { id: 'london', name: 'London', short: 'London', tz: 'Europe/London', offset_minutes: 0, lat: 51.51, lon: -0.13, local: false },
    { id: 'dubai', name: 'Dubai', short: 'Dubai', tz: 'Asia/Dubai', offset_minutes: 240, lat: 25.20, lon: 55.27, local: false },
    { id: 'tokyo', name: 'Tokyo', short: 'Tokyo', tz: 'Asia/Tokyo', offset_minutes: 540, lat: 35.68, lon: 139.69, local: false },
    { id: 'paris', name: 'Paris', short: 'Paris', tz: 'Europe/Paris', offset_minutes: 60, lat: 48.86, lon: 2.35, local: false },
    { id: 'lisbon', name: 'Lisbon', short: 'Lisbon', tz: 'Europe/Lisbon', offset_minutes: 0, lat: 38.72, lon: -9.14, local: false },
    { id: 'madrid', name: 'Madrid', short: 'Madrid', tz: 'Europe/Madrid', offset_minutes: 60, lat: 40.42, lon: -3.70, local: false },
    { id: 'los_angeles', name: 'Los Angeles', short: 'Los Angeles', tz: 'America/Los_Angeles', offset_minutes: -480, lat: 34.05, lon: -118.24, local: false },
    { id: 'mexico_city', name: 'Mexico City', short: 'Mexico City', tz: 'America/Mexico_City', offset_minutes: -360, lat: 19.43, lon: -99.13, local: false },
    { id: 'buenos_aires', name: 'Buenos Aires', short: 'Buenos Aires', tz: 'America/Argentina/Buenos_Aires', offset_minutes: -180, lat: -34.60, lon: -58.38, local: false },
    { id: 'sydney', name: 'Sydney', short: 'Sydney', tz: 'Australia/Sydney', offset_minutes: 660, lat: -33.87, lon: 151.21, local: false },
    { id: 'seoul', name: 'Seoul', short: 'Seoul', tz: 'Asia/Seoul', offset_minutes: 540, lat: 37.57, lon: 126.98, local: false },
    { id: 'singapore', name: 'Singapore', short: 'Singapore', tz: 'Asia/Singapore', offset_minutes: 480, lat: 1.35, lon: 103.82, local: false },
    { id: 'cairo', name: 'Cairo', short: 'Cairo', tz: 'Africa/Cairo', offset_minutes: 120, lat: 30.04, lon: 31.24, local: false },
    { id: 'johannesburg', name: 'Johannesburg', short: 'Johannesburg', tz: 'Africa/Johannesburg', offset_minutes: 120, lat: -26.20, lon: 28.04, local: false }
  ];

  function normalizeCityId(raw) {
    const s = String(raw || '').trim().toLowerCase();
    if (s === 'ny' || s === 'new_york') return 'new_york';
    if (s === 'sp' || s === 'sao_paulo') return 'sao_paulo';
    if (s === 'lon' || s === 'london') return 'london';
    if (s === 'dxb' || s === 'dubai') return 'dubai';
    if (s === 'tyo' || s === 'tokyo') return 'tokyo';
    return s;
  }

  function showFeedback(elId, msg) {
    const el = document.getElementById(elId);
    if (!el) return;
    if (msg) {
      el.textContent = msg;
      el.classList.remove('hidden');
    } else {
      el.textContent = '';
      el.classList.add('hidden');
    }
  }

  function escapeHtml(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function normalizeSoundId(raw) {
    const trimmed = String(raw || '').trim();
    if (trimmed.startsWith('custom:') && trimmed.length > 7) return trimmed;
    const s = trimmed.toLowerCase();
    if (s === 'alarmes' || s === 'chimes') return 'chimes';
    if (s === 'xilofone' || s === 'xylophone' || s === 'marimba') return 'marimba';
    if (s === 'acordes' || s === 'chords') return 'chords';
    if (s === 'toque' || s === 'tap') return 'tap';
    if (s === 'jingle') return 'jingle';
    if (s === 'transição' || s === 'transicao' || s === 'transition') return 'transition';
    if (s === 'descendente' || s === 'descending') return 'descending';
    if (s === 'salto' || s === 'bounce') return 'bounce';
    if (s === 'eco' || s === 'echo') return 'echo';
    if (s === 'ascendente' || s === 'ascending') return 'ascending';
    return 'chimes';
  }

  function sendIpc(payload) {
    try {
      if (window.ipc && typeof window.ipc.postMessage === 'function') {
        window.ipc.postMessage(JSON.stringify(payload));
      }
    } catch (_) {}
  }

  let appState = {
    alarms: [
      { id: 1, time: '06:30', label: 'Wake up', sound: 'chimes', repeat: true, days: [false, true, true, true, true, true, false], snooze: 10, enabled: true, next: '' },
      { id: 2, time: '09:00', label: 'Daily standup', sound: 'chords', repeat: true, days: [false, true, true, true, true, true, false], snooze: 5, enabled: true, next: '' },
      { id: 3, time: '18:00', label: 'End of workday', sound: 'marimba', repeat: false, days: [false, false, false, false, false, false, false], snooze: 10, enabled: false, next: '' }
    ],
    saved_timers: [
      { id: 1, name: 'Coffee / Tea', secs: 180 },
      { id: 2, name: 'Quick break', secs: 600 }
    ],
    focus_tasks: [
      { id: 1, title: 'Review weekly report', done: false },
      { id: 2, title: 'Reply to priority emails', done: true }
    ],
    world_cities: CITY_CATALOG.slice(0, 5),
    settings: {
      language: 'en',
      theme: 'dark',
      use_24h: true,
      break_minutes: 5,
      skip_breaks: false,
      focus_sound: true,
      focus_ambient: null,
      ambient_volume: 35,
      focus_goal_minutes: 120,
      focus_done_minutes: 0,
      focus_done_date: '',
      alarm_sound: 'chimes',
      alarm_volume: 80,
      default_snooze_minutes: 10,
      background_alarms: true,
      wake_screen: true,
      autostart_minimized: false,
      keep_in_tray: true,
      check_updates_on_start: false
    }
  };

  let systemTheme = 'dark';
  let appMode = 'normal';
  let ringAlarmId = null;
  let isCompact = false;
  let previewSource = null;
  let compareShiftHours = 0;
  let lastUpdateInfo = null;
  let customSounds = [];

  function langPack() {
    const dict = window.HORUS_I18N || {};
    const code = appState.settings.language || 'en';
    return dict[code] || dict.en || {};
  }

  function t(key, vars) {
    const p = langPack();
    const fallback = (window.HORUS_I18N && window.HORUS_I18N.en) || {};
    let str = p[key] !== undefined ? p[key] : (fallback[key] !== undefined ? fallback[key] : key);
    if (vars && typeof str === 'string') {
      Object.keys(vars).forEach(k => {
        str = str.replace(new RegExp(`\\{${k}\\}`, 'g'), String(vars[k]));
      });
    }
    return str;
  }

  function chimeName(soundId) {
    const norm = normalizeSoundId(soundId);
    if (norm.startsWith('custom:')) {
      return norm.slice(7).replace(/\.(mp3|wav|ogg|flac|m4a|aac)$/i, '');
    }
    const p = langPack();
    const fb = (window.HORUS_I18N && window.HORUS_I18N.en && window.HORUS_I18N.en.chimes) || {};
    return (p.chimes && p.chimes[norm]) || fb[norm] || norm;
  }

  function ambientLabel(ambientId) {
    if (ambientId === 'rain') return t('ambientRain');
    if (ambientId === 'brown_noise') return t('ambientBrown');
    if (ambientId === 'fireplace') return t('ambientFireplace');
    return '';
  }

  function cityShortName(city) {
    const id = normalizeCityId(city && city.id);
    const p = langPack();
    const fb = (window.HORUS_I18N && window.HORUS_I18N.en && window.HORUS_I18N.en.cities) || {};
    return (p.cities && p.cities[id]) || fb[id] || (city && city.short) || id;
  }

  function cityDisplayName(city) {
    const shortName = cityShortName(city);
    if (city && city.local) return t('localTimeCity', { city: shortName });
    return shortName;
  }

  function populateSoundSelect(selectEl) {
    if (!selectEl) return;
    const prev = normalizeSoundId(selectEl.value || appState.settings.alarm_sound);
    let html = CHIME_IDS.map(id => `<option value="${id}">${escapeHtml(chimeName(id))}</option>`).join('');
    if (Array.isArray(customSounds) && customSounds.length > 0) {
      const opts = customSounds
        .map(fname => {
          const id = `custom:${fname}`;
          const label = fname.replace(/\.(mp3|wav|ogg|flac|m4a|aac)$/i, '');
          return `<option value="${escapeHtml(id)}">${escapeHtml(label)}</option>`;
        })
        .join('');
      html += `<optgroup label="${escapeHtml(t('customSoundsGroup'))}">${opts}</optgroup>`;
    }
    selectEl.innerHTML = html;
    selectEl.value = prev;
    if (!selectEl.value) selectEl.value = 'chimes';
  }

  function applyLanguage() {
    const p = langPack();
    document.documentElement.lang = p.locale || 'en';

    document.querySelectorAll('[data-i18n]').forEach(el => {
      const k = el.getAttribute('data-i18n');
      if (k) el.textContent = t(k);
    });
    document.querySelectorAll('[data-i18n-placeholder]').forEach(el => {
      const k = el.getAttribute('data-i18n-placeholder');
      if (k) el.setAttribute('placeholder', t(k));
    });
    document.querySelectorAll('[data-i18n-title]').forEach(el => {
      const k = el.getAttribute('data-i18n-title');
      if (k) el.setAttribute('title', t(k));
    });

    populateSoundSelect(document.getElementById('setting-alarm-sound'));
    populateSoundSelect(document.getElementById('input-alarm-sound'));

    document.getElementById('ambient-status').textContent = activeAmbientName
      ? t('ambientPlaying', { name: ambientLabel(activeAmbientName) })
      : t('ambientOff');

    renderAlarms();
    renderSavedTimers();
    renderFocusTasks();
    renderCities();
    if (appMode !== 'ring') drawDayNightCurve();
    updateFocusDOM();
    updateTimerDOM();
    updateStopwatchDOM();
    renderLaps();
    updatePreviewButtonsUI();
    renderUpdateBanner();
    if (appMode === 'ring') setupRingView();
  }

  function persistState() {
    sendIpc({ cmd: 'save_state', state: appState });
  }

  function resolvedTheme() {
    if (appState.settings.theme === 'system') return systemTheme === 'light' ? 'light' : 'dark';
    return appState.settings.theme === 'light' ? 'light' : 'dark';
  }

  function applyThemeDOM() {
    const shell = document.getElementById('app-shell');
    if (shell) shell.setAttribute('data-app-theme', resolvedTheme());
    document.querySelectorAll('[data-setting-theme]').forEach(btn => {
      btn.setAttribute('data-active', btn.dataset.settingTheme === appState.settings.theme ? 'true' : 'false');
    });
    drawDayNightCurve();
  }

  // Titlebar Controls
  const dragEl = document.getElementById('titlebar-drag');
  dragEl.addEventListener('mousedown', e => {
    if (e.button === 0) sendIpc({ cmd: 'window_drag' });
  });
  dragEl.addEventListener('dblclick', () => {
    if (appMode === 'normal' && !isCompact) sendIpc({ cmd: 'window_toggle_maximize' });
  });
  ['btn-win-min', 'btn-win-max', 'btn-win-close'].forEach(id => {
    const el = document.getElementById(id);
    if (el) el.addEventListener('mousedown', e => e.stopPropagation());
  });
  document.getElementById('btn-win-min').addEventListener('click', e => {
    e.stopPropagation();
    sendIpc({ cmd: 'window_minimize' });
  });
  document.getElementById('btn-win-max').addEventListener('click', e => {
    e.stopPropagation();
    if (appMode === 'normal' && !isCompact) sendIpc({ cmd: 'window_toggle_maximize' });
  });
  document.getElementById('btn-win-close').addEventListener('click', e => {
    e.stopPropagation();
    sendIpc({ cmd: 'window_close' });
  });

  function setCompactUI(compact, notifyHost = true) {
    isCompact = Boolean(compact);
    document.getElementById('stage-desktop').classList.toggle('hidden', isCompact || appMode === 'ring');
    document.getElementById('stage-mini').classList.toggle('hidden', !isCompact || appMode === 'ring');
    if (notifyHost) sendIpc({ cmd: 'window_set_compact', compact: isCompact });
  }

  window.__horusSetCompactUI = compact => setCompactUI(compact, false);

  document.getElementById('btn-timer-compact').addEventListener('click', () => setCompactUI(true, true));
  document.getElementById('btn-mini-expand').addEventListener('click', () => setCompactUI(false, true));

  // Audio Controller (Rust native rodio loop)
  function updatePreviewButtonsUI() {
    const iconModal = document.getElementById('icon-modal-preview');
    const btnSettings = document.getElementById('btn-preview-alarm-sound');
    const banner = document.getElementById('timer-ringing-banner');
    const presetsRow = document.getElementById('timer-presets-row');

    if (iconModal) iconModal.textContent = previewSource === 'modal' ? '⏹' : '▶';
    if (btnSettings) btnSettings.textContent = previewSource === 'settings' ? t('stopPreviewBtn') : t('listenBtn');
    const isTimerRinging = previewSource === 'timer';
    if (banner) banner.classList.toggle('hidden', !isTimerRinging);
    if (presetsRow) presetsRow.classList.toggle('hidden', isTimerRinging);
  }

  function stopRustAudio() {
    previewSource = null;
    sendIpc({ cmd: 'audio_stop' });
    updatePreviewButtonsUI();
  }

  function togglePreviewLoop(source, sound) {
    if (previewSource === source) {
      stopRustAudio();
      return;
    }
    previewSource = source;
    sendIpc({
      cmd: 'audio_start_loop',
      sound: normalizeSoundId(sound || appState.settings.alarm_sound),
      volume: Number(appState.settings.alarm_volume || 80)
    });
    updatePreviewButtonsUI();
  }

  // Focus Ambient Audio (Custom .mp3/.ogg/.wav if present, otherwise warm stereo Web Audio synth)
  let audioCtx = null;
  let ambientNodes = null;
  let activeAmbientName = null;
  let ambientSeq = 0;

  function getAudioCtx() {
    if (!audioCtx && (window.AudioContext || window.webkitAudioContext)) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      audioCtx = new Ctx();
    }
    if (audioCtx && audioCtx.state === 'suspended') audioCtx.resume();
    return audioCtx;
  }

  function stopAmbient() {
    ambientSeq++;
    if (ambientNodes) {
      try {
        ambientNodes.sources.forEach(s => { try { s.stop(); s.disconnect(); } catch (_) {} });
        if (ambientNodes.master) ambientNodes.master.disconnect();
      } catch (_) {}
      ambientNodes = null;
    }
    activeAmbientName = null;
  }

  function ambientTargetGain() {
    const vol = Number(appState.settings.ambient_volume ?? 35);
    return Math.max(0.015, Math.min(0.42, (vol / 100) * 0.36));
  }

  function crossfadeLoopEdges(buf, fadeSamples) {
    const len = buf.length;
    for (let chIdx = 0; chIdx < buf.numberOfChannels; chIdx++) {
      const ch = buf.getChannelData(chIdx);
      for (let i = 0; i < fadeSamples; i++) {
        const ratio = i / fadeSamples;
        const a = Math.sin(ratio * Math.PI * 0.5);
        const b = Math.cos(ratio * Math.PI * 0.5);
        const tailIdx = len - fadeSamples + i;
        ch[i] = ch[i] * a + ch[tailIdx] * b;
      }
    }
  }

  async function tryFetchCustomAmbient(ctx, id) {
    for (const ext of ['mp3', 'ogg', 'wav']) {
      try {
        const res = await fetch(`http://horus.localhost/sounds/ambient/${id}.${ext}`);
        if (res.ok) {
          const arr = await res.arrayBuffer();
          return await ctx.decodeAudioData(arr);
        }
      } catch (_) {}
    }
    return null;
  }

  async function startAmbient(id) {
    stopAmbient();
    const seq = ambientSeq;
    const ctx = getAudioCtx();
    if (!ctx) return;

    activeAmbientName = id;
    const master = ctx.createGain();
    master.gain.setValueAtTime(0.0001, ctx.currentTime);
    master.gain.linearRampToValueAtTime(ambientTargetGain(), ctx.currentTime + 0.9);
    master.connect(ctx.destination);

    const customBuf = await tryFetchCustomAmbient(ctx, id);
    if (seq !== ambientSeq) {
      master.disconnect();
      return;
    }

    const sources = [];
    if (customBuf) {
      const src = ctx.createBufferSource();
      src.buffer = customBuf;
      src.loop = true;
      src.connect(master);
      src.start();
      sources.push(src);
      ambientNodes = { master, sources };
      return;
    }

    const sr = ctx.sampleRate;
    const len = sr * 10;
    const fadeLen = Math.floor(sr * 0.35);

    if (id === 'rain') {
      const buf = ctx.createBuffer(2, len, sr);
      for (let c = 0; c < 2; c++) {
        const ch = buf.getChannelData(c);
        let b0 = 0, b1 = 0, b2 = 0, b3 = 0;
        for (let i = 0; i < len; i++) {
          const w = Math.random() * 2 - 1;
          b0 = 0.99886 * b0 + w * 0.0555179;
          b1 = 0.99332 * b1 + w * 0.0750759;
          b2 = 0.96900 * b2 + w * 0.1538520;
          b3 = 0.86650 * b3 + w * 0.3104856;
          ch[i] = (b0 + b1 + b2 + b3 + w * 0.04) * 0.085;
        }
      }
      crossfadeLoopEdges(buf, fadeLen);

      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.loop = true;

      const hp = ctx.createBiquadFilter();
      hp.type = 'highpass';
      hp.frequency.value = 135;

      const lp1 = ctx.createBiquadFilter();
      lp1.type = 'lowpass';
      lp1.frequency.value = 760;
      lp1.Q.value = 0.45;

      const lp2 = ctx.createBiquadFilter();
      lp2.type = 'lowpass';
      lp2.frequency.value = 1100;
      lp2.Q.value = 0.4;

      const lfo = ctx.createOscillator();
      lfo.type = 'sine';
      lfo.frequency.value = 0.08;
      const lfoGain = ctx.createGain();
      lfoGain.gain.value = 120;
      lfo.connect(lfoGain);
      lfoGain.connect(lp1.frequency);

      src.connect(hp);
      hp.connect(lp1);
      lp1.connect(lp2);
      lp2.connect(master);
      src.start();
      lfo.start();
      sources.push(src, lfo);
    } else if (id === 'brown_noise') {
      const buf = ctx.createBuffer(2, len, sr);
      for (let c = 0; c < 2; c++) {
        const ch = buf.getChannelData(c);
        let lastOut = 0;
        let maxAbs = 0.001;
        for (let i = 0; i < len; i++) {
          const w = Math.random() * 2 - 1;
          lastOut = (lastOut + 0.016 * w) / 1.016;
          ch[i] = lastOut;
          if (Math.abs(lastOut) > maxAbs) maxAbs = Math.abs(lastOut);
        }
        const norm = 0.52 / maxAbs;
        for (let i = 0; i < len; i++) ch[i] *= norm;
      }
      crossfadeLoopEdges(buf, fadeLen);

      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.loop = true;

      const lp = ctx.createBiquadFilter();
      lp.type = 'lowpass';
      lp.frequency.value = 175;
      lp.Q.value = 0.6;

      src.connect(lp);
      lp.connect(master);
      src.start();
      sources.push(src);
    } else {
      const buf = ctx.createBuffer(2, len, sr);
      for (let c = 0; c < 2; c++) {
        const ch = buf.getChannelData(c);
        let rumble = 0;
        let nextPop = Math.floor(sr * (0.25 + Math.random() * 0.7));
        let popAmp = 0;
        let popPhase = 0;
        let popFreq = 680;
        for (let i = 0; i < len; i++) {
          const w = Math.random() * 2 - 1;
          rumble = (rumble + 0.014 * w) / 1.014;
          let sample = rumble * 1.45;
          if (i >= nextPop) {
            popAmp = 0.08 + Math.random() * 0.14;
            popPhase = 0;
            popFreq = 460 + Math.random() * 440;
            nextPop = i + Math.floor(sr * (0.22 + Math.random() * 1.15));
          }
          if (popAmp > 0.0005) {
            popPhase += (2 * Math.PI * popFreq) / sr;
            sample += Math.sin(popPhase) * popAmp;
            popAmp *= 0.9965;
          }
          ch[i] = Math.max(-0.9, Math.min(0.9, sample));
        }
      }
      crossfadeLoopEdges(buf, fadeLen);

      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.loop = true;

      const warmLp = ctx.createBiquadFilter();
      warmLp.type = 'lowpass';
      warmLp.frequency.value = 620;
      warmLp.Q.value = 0.55;

      const subShelf = ctx.createBiquadFilter();
      subShelf.type = 'lowshelf';
      subShelf.frequency.value = 140;
      subShelf.gain.value = 4.5;

      src.connect(warmLp);
      warmLp.connect(subShelf);
      subShelf.connect(master);
      src.start();
      sources.push(src);
    }

    ambientNodes = { master, sources };
  }

  // Tab Navigation
  const tabs = ['focus', 'timer', 'alarms', 'stopwatch', 'world', 'settings'];
  function selectTab(tab) {
    if (previewSource === 'modal' || previewSource === 'settings') stopRustAudio();
    tabs.forEach(tName => {
      const el = document.getElementById('view-' + tName);
      if (el) el.classList.toggle('hidden', tName !== tab);
    });
    document.querySelectorAll('[data-tab]').forEach(b => {
      b.setAttribute('data-active', b.dataset.tab === tab ? 'true' : 'false');
    });
    if (tab === 'world') requestAnimationFrame(() => drawDayNightCurve());
    if (tab === 'settings' || tab === 'alarms') sendIpc({ cmd: 'refresh_custom_sounds' });
  }
  document.querySelectorAll('[data-tab]').forEach(b => b.addEventListener('click', () => selectTab(b.dataset.tab)));

  // Precision 60-Tick SVG Dial Builder
  function buildTicks(groupId) {
    const g = document.getElementById(groupId);
    if (!g) return [];
    const lines = [];
    let html = '';
    for (let i = 0; i < 60; i++) {
      const angle = i * 6;
      const isMajor = i % 5 === 0;
      const isTop = i === 0;
      const y1 = isMajor ? 16 : 19;
      const y2 = 24;
      const width = isTop ? 2.6 : (isMajor ? 1.8 : 1.1);
      html += `<line x1="130" y1="${y1}" x2="130" y2="${y2}" stroke="var(--tick)" stroke-width="${width}" stroke-linecap="round" transform="rotate(${angle} 130 130)"/>`;
    }
    g.innerHTML = html;
    g.querySelectorAll('line').forEach(l => lines.push(l));
    return lines;
  }

  const timerTicks = buildTicks('timer-ticks');
  const miniTicks = buildTicks('mini-ticks');
  const focusTicks = buildTicks('focus-ticks');
  const swTicks = buildTicks('sw-ticks');

  function updateDialVisual(arcEl, tipEl, tickEls, progress) {
    const p = Math.max(0, Math.min(1, Number.isFinite(progress) ? progress : 0));
    if (arcEl) arcEl.setAttribute('stroke-dashoffset', (CIRC * (1 - p)).toFixed(2));
    if (tipEl) tipEl.setAttribute('transform', `rotate(${(p * 360).toFixed(2)} 130 130)`);
    const litCount = Math.round(p * 60);
    for (let i = 0; i < tickEls.length; i++) {
      tickEls[i].setAttribute('stroke', (i === 0 || i <= litCount) ? 'var(--tick-lit)' : 'var(--tick)');
    }
  }

  function formatClock(ms) {
    const s = Math.max(0, Math.ceil(ms / 1000));
    const pad = n => String(n).padStart(2, '0');
    if (s <= 3600) {
      const m = Math.floor(s / 60);
      const rem = s % 60;
      return `${pad(m)}:${pad(rem)}`;
    }
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const rem = s % 60;
    return `${pad(h)}:${pad(m)}:${pad(rem)}`;
  }

  function formatFocusClock(ms) {
    const s = Math.max(0, Math.ceil(ms / 1000));
    const totalMins = Math.floor(s / 60);
    const rem = s % 60;
    const pad = n => String(n).padStart(2, '0');
    return `${pad(totalMins)}:${pad(rem)}`;
  }

  // ================= TIMER =================
  let timerTotalMs = 300000;
  let timerRemMs = 300000;
  let timerRunning = false;
  let timerPresetSec = 300;
  let customTimerLabel = null;

  function currentTimerLabel() {
    if (customTimerLabel) return customTimerLabel;
    if (timerPresetSec > 3600) return t('timerLabelHour');
    return t('timerLabelMin', { m: Math.round(timerPresetSec / 60) });
  }

  function updateTimerDOM() {
    const str = formatClock(timerRemMs);
    const progress = timerTotalMs > 0 ? 1 - (timerRemMs / timerTotalMs) : 0;
    const statusText = timerRunning ? t('timerRunning') : (timerRemMs <= 0 ? t('timerDone') : (timerRemMs < timerTotalMs ? t('timerPaused') : t('timerReady')));
    const btnText = timerRunning ? t('pauseBtn') : t('startBtn');
    const lbl = currentTimerLabel();

    ['timer', 'mini'].forEach(p => {
      const disp = document.getElementById(p + '-display');
      disp.classList.toggle('has-hours', str.length > 5);
      disp.textContent = str;
      document.getElementById(p + '-subtitle').textContent = lbl;
      document.getElementById(p + '-status-label').textContent = statusText;
      document.getElementById('label-' + p + '-toggle').textContent =
        (p === 'mini' && previewSource === 'timer') ? t('stopAlarm') : btnText;
    });
    updateDialVisual(document.getElementById('timer-arc'), document.getElementById('timer-tip'), timerTicks, progress);
    updateDialVisual(document.getElementById('mini-arc'), document.getElementById('mini-tip'), miniTicks, progress);
  }

  function toggleTimer() {
    if (previewSource === 'timer') {
      resetTimer();
      return;
    }
    if (timerRemMs <= 0) timerRemMs = timerTotalMs;
    timerRunning = !timerRunning;
    updateTimerDOM();
  }

  function resetTimer() {
    if (previewSource === 'timer') stopRustAudio();
    timerRunning = false;
    timerRemMs = timerTotalMs;
    updateTimerDOM();
  }

  document.getElementById('btn-timer-toggle').addEventListener('click', toggleTimer);
  document.getElementById('btn-mini-toggle').addEventListener('click', toggleTimer);
  document.getElementById('btn-timer-reset').addEventListener('click', resetTimer);
  document.getElementById('btn-mini-reset').addEventListener('click', resetTimer);
  document.getElementById('btn-stop-timer-alarm').addEventListener('click', resetTimer);

  document.querySelectorAll('[data-preset]').forEach(btn => {
    btn.addEventListener('click', () => {
      if (previewSource === 'timer') stopRustAudio();
      const sec = Number(btn.dataset.preset);
      timerPresetSec = sec;
      customTimerLabel = null;
      timerTotalMs = sec * 1000;
      timerRemMs = timerTotalMs;
      timerRunning = true;
      document.querySelectorAll('[data-preset]').forEach(b => {
        b.setAttribute('data-active', b.dataset.preset === String(sec) ? 'true' : 'false');
      });
      updateTimerDOM();
    });
  });

  function renderSavedTimers() {
    const list = document.getElementById('saved-timers-list');
    if (!list) return;
    if (!appState.saved_timers.length) {
      list.innerHTML = `<div class="card-2" style="padding:18px; text-align:center; font-size:12px; color:var(--muted);">${escapeHtml(t('savedTimersEmpty'))}</div>`;
      return;
    }
    list.innerHTML = appState.saved_timers.map(tm => `
      <div class="card-2 saved-timer-card" data-use-timer="${tm.id}">
        <div style="min-width:0; flex:1;">
          <div style="font-size:12px; color:var(--muted); font-weight:500; overflow:hidden; text-overflow:ellipsis; white-space:nowrap;">${escapeHtml(tm.name)}</div>
          <div class="font-clock" style="font-size:22px; font-weight:700; margin-top:2px;">${formatClock(tm.secs * 1000)}</div>
        </div>
        <div style="display:flex; align-items:center; gap:6px; flex-shrink:0;">
          <button type="button" data-del-timer="${tm.id}" class="secondary-btn" style="padding:5px 9px; font-size:12px; color:var(--muted);">×</button>
          <span style="padding:6px 12px; border-radius:9px; font-size:12px; font-weight:600; background-color:var(--accent-soft); color:var(--accent);">${escapeHtml(t('useBtn'))}</span>
        </div>
      </div>
    `).join('');

    list.querySelectorAll('[data-use-timer]').forEach(card => {
      card.addEventListener('click', () => {
        const id = Number(card.dataset.useTimer);
        const item = appState.saved_timers.find(x => x.id === id);
        if (!item) return;
        if (previewSource === 'timer') stopRustAudio();
        timerTotalMs = item.secs * 1000;
        timerRemMs = timerTotalMs;
        timerRunning = true;
        customTimerLabel = item.name;
        document.querySelectorAll('[data-preset]').forEach(b => b.setAttribute('data-active', b.dataset.preset === String(item.secs) ? 'true' : 'false'));
        updateTimerDOM();
      });
    });

    list.querySelectorAll('[data-del-timer]').forEach(btn => {
      btn.addEventListener('click', e => {
        e.stopPropagation();
        const id = Number(btn.dataset.delTimer);
        appState.saved_timers = appState.saved_timers.filter(x => x.id !== id);
        renderSavedTimers();
        persistState();
      });
    });
  }

  document.getElementById('btn-toggle-new-timer').addEventListener('click', () => {
    showFeedback('new-timer-feedback', '');
    document.getElementById('new-timer-form').classList.toggle('hidden');
  });
  document.getElementById('btn-cancel-new-timer').addEventListener('click', () => {
    showFeedback('new-timer-feedback', '');
    document.getElementById('new-timer-form').classList.add('hidden');
  });
  document.getElementById('new-timer-form').addEventListener('submit', e => {
    e.preventDefault();
    showFeedback('new-timer-feedback', '');
    if (appState.saved_timers.length >= MAX_SAVED_TIMERS) {
      showFeedback('new-timer-feedback', t('limitReachedErr', { n: MAX_SAVED_TIMERS }));
      return;
    }
    const name = document.getElementById('new-timer-name').value.trim() || t('navTimer');
    const mins = Math.max(1, Math.min(360, Number(document.getElementById('new-timer-mins').value) || 10));
    const secs = mins * 60;
    const normName = name.toLowerCase();
    const isDuplicate = appState.saved_timers.some(
      tm => String(tm.name || '').trim().toLowerCase() === normName && Number(tm.secs) === secs
    );
    if (isDuplicate) {
      showFeedback('new-timer-feedback', t('duplicateTimerErr'));
      return;
    }
    appState.saved_timers.push({ id: Date.now(), name, secs });
    document.getElementById('new-timer-name').value = '';
    document.getElementById('new-timer-form').classList.add('hidden');
    renderSavedTimers();
    persistState();
  });

  // ================= FOCUS =================
  let focusTotalMs = 1500000;
  let focusRemMs = 1500000;
  let focusRunning = false;
  let focusCreditedMins = 0;

  function todayDateKey() {
    const d = new Date();
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  function syncFocusDateRollover() {
    const today = todayDateKey();
    if (appState.settings.focus_done_date !== today) {
      appState.settings.focus_done_date = today;
      appState.settings.focus_done_minutes = 0;
    }
  }

  function updateFocusDOM() {
    syncFocusDateRollover();
    const progress = focusTotalMs > 0 ? 1 - (focusRemMs / focusTotalMs) : 0;
    const focusStr = formatFocusClock(focusRemMs);
    const focusDisp = document.getElementById('focus-display');
    focusDisp.classList.remove('has-hours');
    focusDisp.textContent = focusStr;
    document.getElementById('focus-status-label').textContent = focusRunning
      ? t('focusRunning')
      : (focusRemMs === 0 ? t('focusDone') : (focusRemMs < focusTotalMs ? t('timerPaused') : t('focusReady')));
    document.getElementById('btn-focus-toggle').textContent = focusRunning ? t('focusPause') : t('focusStart');
    document.getElementById('focus-cycle-badge').textContent = appState.settings.skip_breaks
      ? t('focusNoBreakBadge')
      : t('focusBreakBadge', { m: appState.settings.break_minutes });

    const goalMins = Math.max(15, Math.min(480, Number(appState.settings.focus_goal_minutes || 120)));
    const doneMins = Math.max(0, Number(appState.settings.focus_done_minutes || 0));
    const pct = Math.min(100, Math.round((doneMins / goalMins) * 100));
    document.getElementById('focus-goal-text').textContent = `${doneMins} / ${goalMins} min`;
    document.getElementById('focus-goal-bar').style.width = `${pct}%`;

    updateDialVisual(document.getElementById('focus-arc'), document.getElementById('focus-tip'), focusTicks, progress);
  }

  document.getElementById('btn-focus-goal-dec').addEventListener('click', () => {
    const cur = Number(appState.settings.focus_goal_minutes || 120);
    appState.settings.focus_goal_minutes = Math.max(15, cur - 15);
    updateFocusDOM();
    persistState();
  });
  document.getElementById('btn-focus-goal-inc').addEventListener('click', () => {
    const cur = Number(appState.settings.focus_goal_minutes || 120);
    appState.settings.focus_goal_minutes = Math.min(480, cur + 15);
    updateFocusDOM();
    persistState();
  });
  document.getElementById('btn-focus-goal-reset').addEventListener('click', () => {
    appState.settings.focus_done_date = todayDateKey();
    appState.settings.focus_done_minutes = 0;
    updateFocusDOM();
    persistState();
  });

  document.getElementById('btn-focus-toggle').addEventListener('click', () => {
    if (focusRemMs <= 0) {
      focusRemMs = focusTotalMs;
      focusCreditedMins = 0;
    }
    focusRunning = !focusRunning;
    updateFocusDOM();
  });
  document.getElementById('btn-focus-reset').addEventListener('click', () => {
    focusRunning = false;
    focusRemMs = focusTotalMs;
    focusCreditedMins = 0;
    updateFocusDOM();
  });

  document.querySelectorAll('[data-focus-min]').forEach(btn => {
    btn.addEventListener('click', () => {
      const m = Number(btn.dataset.focusMin);
      focusTotalMs = m * 60000;
      focusRemMs = focusTotalMs;
      focusRunning = false;
      focusCreditedMins = 0;
      document.querySelectorAll('[data-focus-min]').forEach(b => b.setAttribute('data-active', b.dataset.focusMin === String(m) ? 'true' : 'false'));
      updateFocusDOM();
    });
  });

  document.querySelectorAll('[data-ambient]').forEach(btn => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.ambient;
      if (activeAmbientName === id) {
        stopAmbient();
        appState.settings.focus_ambient = null;
      } else {
        startAmbient(id);
        appState.settings.focus_ambient = id;
      }
      document.querySelectorAll('[data-ambient]').forEach(b => b.setAttribute('data-active', b.dataset.ambient === activeAmbientName ? 'true' : 'false'));
      document.getElementById('ambient-status').textContent = activeAmbientName
        ? t('ambientPlaying', { name: ambientLabel(activeAmbientName) })
        : t('ambientOff');
      persistState();
    });
  });

  function renderFocusTasks() {
    const list = document.getElementById('focus-tasks-list');
    const doneCount = appState.focus_tasks.filter(x => x.done).length;
    document.getElementById('focus-tasks-count').textContent = t('tasksCount', { done: doneCount, total: appState.focus_tasks.length });

    if (!appState.focus_tasks.length) {
      list.innerHTML = `<div class="card-2" style="padding:14px; text-align:center; font-size:12px; color:var(--muted);">${escapeHtml(t('tasksEmpty'))}</div>`;
      return;
    }

    list.innerHTML = appState.focus_tasks.map(task => `
      <div class="card-2 task-row">
        <label style="display:flex; align-items:center; gap:10px; flex:1; cursor:pointer; min-width:0;">
          <input type="checkbox" data-task-toggle="${task.id}" ${task.done ? 'checked' : ''} style="accent-color:var(--accent); width:15px; height:15px;" />
          <span style="font-size:13px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; ${task.done ? 'text-decoration:line-through; color:var(--muted);' : ''}">${escapeHtml(task.title)}</span>
        </label>
        <button type="button" data-task-del="${task.id}" class="secondary-btn" style="padding:2px 8px; font-size:12px; color:var(--muted); border:none; background:transparent;">×</button>
      </div>
    `).join('');

    list.querySelectorAll('[data-task-toggle]').forEach(chk => {
      chk.addEventListener('change', () => {
        const item = appState.focus_tasks.find(x => x.id === Number(chk.dataset.taskToggle));
        if (item) {
          item.done = chk.checked;
          renderFocusTasks();
          persistState();
        }
      });
    });

    list.querySelectorAll('[data-task-del]').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = Number(btn.dataset.taskDel);
        appState.focus_tasks = appState.focus_tasks.filter(x => x.id !== id);
        renderFocusTasks();
        persistState();
      });
    });
  }

  document.getElementById('focus-task-form').addEventListener('submit', e => {
    e.preventDefault();
    showFeedback('focus-task-feedback', '');
    const inp = document.getElementById('focus-task-input');
    const title = inp.value.trim();
    if (!title) return;
    if (appState.focus_tasks.length >= MAX_FOCUS_TASKS) {
      showFeedback('focus-task-feedback', t('limitReachedErr', { n: MAX_FOCUS_TASKS }));
      return;
    }
    const normTitle = title.toLowerCase();
    if (appState.focus_tasks.some(tk => String(tk.title || '').trim().toLowerCase() === normTitle)) {
      showFeedback('focus-task-feedback', t('duplicateTaskErr'));
      return;
    }
    appState.focus_tasks.unshift({ id: Date.now(), title, done: false });
    inp.value = '';
    renderFocusTasks();
    persistState();
  });

  // ================= STOPWATCH =================
  let swElapsedMs = 0;
  let swRunning = false;
  let swLaps = [];

  function formatStopwatchParts(ms) {
    const capped = Math.max(0, Math.min(MAX_SW_MS, ms));
    const totalCs = Math.floor(capped / 10);
    const cs = totalCs % 100;
    const totalSecs = Math.floor(totalCs / 100);
    const s = totalSecs % 60;
    const totalMins = Math.floor(totalSecs / 60);
    const m = totalMins % 60;
    const h = Math.floor(totalMins / 60);
    const pad = n => String(n).padStart(2, '0');
    const hasHours = h > 0;
    const main = hasHours ? `${pad(h)}:${pad(m)}:${pad(s)}` : `${pad(totalMins)}:${pad(s)}`;
    return { main, centis: `.${pad(cs)}`, hasHours };
  }

  function updateStopwatchDOM() {
    const parts = formatStopwatchParts(swElapsedMs);
    const mainEl = document.getElementById('sw-display');
    const csEl = document.getElementById('sw-centis');
    mainEl.textContent = parts.main;
    csEl.textContent = parts.centis;
    mainEl.classList.toggle('compact', parts.hasHours);
    csEl.classList.toggle('compact', parts.hasHours);

    document.getElementById('sw-status-label').textContent = swRunning ? t('swRunning') : (swElapsedMs > 0 ? t('swPaused') : t('swReady'));
    document.getElementById('btn-sw-toggle').textContent = swRunning ? t('pauseBtn') : t('startBtn');
    updateDialVisual(document.getElementById('sw-arc'), document.getElementById('sw-tip'), swTicks, (swElapsedMs % 60000) / 60000);
  }

  function renderLaps() {
    const list = document.getElementById('sw-laps-list');
    document.getElementById('sw-lap-count').textContent = swLaps.length === 1 ? t('lapCountOne') : t('lapCountMany', { n: swLaps.length });
    if (!swLaps.length) {
      list.innerHTML = `<div class="card-2" style="padding:20px; text-align:center; font-size:12px; color:var(--muted);">${escapeHtml(t('lapsEmpty'))}</div>`;
      return;
    }
    list.innerHTML = swLaps.map((lap, idx) => {
      const num = swLaps.length - idx;
      const dp = formatStopwatchParts(lap.delta);
      const tp = formatStopwatchParts(lap.total);
      return `
        <div class="card-2 lap-row">
          <span class="font-clock" style="color:var(--muted);">${escapeHtml(t('lapRowLabel', { n: String(num).padStart(2, '0') }))}</span>
          <span class="font-clock" style="font-weight:600;">+${dp.main}${dp.centis}</span>
          <span class="font-clock" style="color:var(--muted);">${tp.main}${tp.centis}</span>
        </div>
      `;
    }).join('');
  }

  document.getElementById('btn-sw-toggle').addEventListener('click', () => {
    swRunning = !swRunning;
    updateStopwatchDOM();
  });
  document.getElementById('btn-sw-lap').addEventListener('click', () => {
    if (swElapsedMs <= 0 || swLaps.length >= MAX_SW_LAPS) return;
    const prevTotal = swLaps.length ? swLaps[0].total : 0;
    swLaps.unshift({ total: swElapsedMs, delta: swElapsedMs - prevTotal });
    renderLaps();
  });
  document.getElementById('btn-sw-reset').addEventListener('click', () => {
    swRunning = false;
    swElapsedMs = 0;
    swLaps = [];
    updateStopwatchDOM();
    renderLaps();
  });

  // High-precision 60fps requestAnimationFrame loop
  let lastFrameTs = performance.now();
  function frameLoop(nowTs) {
    const dt = Math.max(0, Math.min(200, nowTs - lastFrameTs));
    lastFrameTs = nowTs;

    if (timerRunning && timerRemMs > 0) {
      timerRemMs = Math.max(0, timerRemMs - dt);
      if (timerRemMs === 0) {
        timerRunning = false;
        previewSource = 'timer';
        sendIpc({
          cmd: 'audio_start_loop',
          sound: normalizeSoundId(appState.settings.alarm_sound),
          volume: Number(appState.settings.alarm_volume || 80)
        });
        sendIpc({
          cmd: 'notify',
          title: t('notifyTimerTitle'),
          body: t('notifyTimerBody', { label: currentTimerLabel() })
        });
        updatePreviewButtonsUI();
      }
      updateTimerDOM();
    }

    if (focusRunning && focusRemMs > 0) {
      focusRemMs = Math.max(0, focusRemMs - dt);
      const elapsedWholeMins = Math.floor(Math.max(0, focusTotalMs - focusRemMs) / 60000);
      if (elapsedWholeMins > focusCreditedMins) {
        const delta = elapsedWholeMins - focusCreditedMins;
        focusCreditedMins = elapsedWholeMins;
        syncFocusDateRollover();
        appState.settings.focus_done_minutes = Number(appState.settings.focus_done_minutes || 0) + delta;
        persistState();
      }
      if (focusRemMs === 0) {
        focusRunning = false;
        const totalSessionMins = Math.round(focusTotalMs / 60000);
        const remaining = Math.max(0, totalSessionMins - focusCreditedMins);
        if (remaining > 0) {
          focusCreditedMins = totalSessionMins;
          syncFocusDateRollover();
          appState.settings.focus_done_minutes = Number(appState.settings.focus_done_minutes || 0) + remaining;
          persistState();
        }
        if (appState.settings.focus_sound) {
          sendIpc({
            cmd: 'audio_play_once',
            sound: normalizeSoundId(appState.settings.alarm_sound),
            volume: Number(appState.settings.alarm_volume || 80)
          });
        }
        sendIpc({
          cmd: 'notify',
          title: t('notifyFocusTitle'),
          body: t('notifyFocusBody')
        });
      }
      updateFocusDOM();
    }

    if (swRunning) {
      swElapsedMs = Math.min(MAX_SW_MS, swElapsedMs + dt);
      if (swElapsedMs >= MAX_SW_MS) swRunning = false;
      updateStopwatchDOM();
    }

    requestAnimationFrame(frameLoop);
  }
  requestAnimationFrame(frameLoop);

  // ================= ALARMS =================
  function formatAlarmTime(hhmm) {
    const [hh, mm] = String(hhmm || '07:00').split(':').map(n => Number(n) || 0);
    if (appState.settings.use_24h) return `${String(hh).padStart(2, '0')}:${String(mm).padStart(2, '0')}`;
    const suffix = hh >= 12 ? 'PM' : 'AM';
    const h12 = hh % 12 === 0 ? 12 : hh % 12;
    return `${String(h12).padStart(2, '0')}:${String(mm).padStart(2, '0')} ${suffix}`;
  }

  function snoozeLabel(mins) {
    if (mins === 0) return t('noSnooze');
    if (mins === 60) return t('snoozeHourShort');
    return t('snoozeMinShort', { m: mins });
  }

  function alarmTimeMinutes(timeStr) {
    const [hh, mm] = String(timeStr || '00:00').split(':').map(Number);
    const h = Number.isFinite(hh) ? Math.max(0, Math.min(23, hh)) : 0;
    const m = Number.isFinite(mm) ? Math.max(0, Math.min(59, mm)) : 0;
    return h * 60 + m;
  }

  function sortAlarmsByTime() {
    if (!Array.isArray(appState.alarms)) return;
    appState.alarms.sort((a, b) => {
      const diff = alarmTimeMinutes(a.time) - alarmTimeMinutes(b.time);
      if (diff !== 0) return diff;
      const lbl = String(a.label || '').localeCompare(String(b.label || ''));
      if (lbl !== 0) return lbl;
      return Number(a.id || 0) - Number(b.id || 0);
    });
  }

  function bindOverlayBackdropClose(overlayEl, closeFn) {
    if (!overlayEl) return;
    let startedOnBackdrop = false;
    overlayEl.addEventListener('mousedown', e => {
      startedOnBackdrop = e.target === overlayEl;
    });
    overlayEl.addEventListener('click', e => {
      if (startedOnBackdrop && e.target === overlayEl) {
        closeFn();
      }
      startedOnBackdrop = false;
    });
  }

  function renderAlarms() {
    const grid = document.getElementById('alarms-grid');
    if (!grid) return;
    sortAlarmsByTime();
    let activeCount = 0;
    const disableAllBtn = document.getElementById('btn-disable-all-alarms');
    const enableAllBtn = document.getElementById('btn-enable-all-alarms');

    if (!appState.alarms.length) {
      grid.innerHTML = `<div class="card panel-pad" style="grid-column:1/-1; text-align:center; color:var(--muted); font-size:13px;">${escapeHtml(t('alarmsEmpty'))}</div>`;
      document.getElementById('alarm-active-badge').textContent = '0';
      if (disableAllBtn) disableAllBtn.disabled = true;
      if (enableAllBtn) enableAllBtn.disabled = true;
      return;
    }

    const daysArr = langPack().dayLetters || ['S', 'M', 'T', 'W', 'T', 'F', 'S'];
    grid.innerHTML = appState.alarms.map(a => {
      if (a.enabled) activeCount++;
      const daysHtml = daysArr.map((d, idx) => {
        const on = a.repeat && Array.isArray(a.days) && a.days[idx];
        return `<span class="day-chip ${on ? 'on' : ''}">${d}</span>`;
      }).join('');
      return `
        <div class="card alarm-card" data-alarm-card="${a.id}" style="opacity:${a.enabled ? '1' : '0.66'};">
          <div style="display:flex; align-items:flex-start; justify-content:space-between; gap:10px;">
            <div style="min-width:0; flex:1;">
              <div class="font-clock" style="font-size:30px; font-weight:700; line-height:1.1;">${formatAlarmTime(a.time)}</div>
              <div style="font-size:13px; font-weight:600; margin-top:4px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap;">${escapeHtml(a.label)}</div>
            </div>
            <button type="button" data-alarm-toggle="${a.id}" data-on="${a.enabled ? 'true' : 'false'}" class="switch-track" style="flex-shrink:0;" aria-label="${escapeHtml(a.label)}">
              <span class="switch-thumb"></span>
            </button>
          </div>
          <div class="days-row">${daysHtml}</div>
          <div style="padding-top:10px; border-top:1px solid var(--border); display:flex; align-items:center; justify-content:space-between; gap:8px; font-size:12px; color:var(--muted);">
            <span style="flex-shrink:0;">${escapeHtml(a.enabled ? (a.next || t('scheduledLabel')) : t('disabledLabel'))}</span>
            <span style="min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; text-align:right;">${escapeHtml(chimeName(a.sound))} • ${escapeHtml(snoozeLabel(Number(a.snooze)))}</span>
          </div>
        </div>
      `;
    }).join('');

    document.getElementById('alarm-active-badge').textContent = String(activeCount);
    if (disableAllBtn) disableAllBtn.disabled = activeCount === 0;
    if (enableAllBtn) enableAllBtn.disabled = activeCount === appState.alarms.length;

    grid.querySelectorAll('[data-alarm-card]').forEach(card => {
      card.addEventListener('click', () => openAlarmModal(Number(card.dataset.alarmCard)));
    });

    grid.querySelectorAll('[data-alarm-toggle]').forEach(btn => {
      btn.addEventListener('click', e => {
        e.stopPropagation();
        const item = appState.alarms.find(x => x.id === Number(btn.dataset.alarmToggle));
        if (item) {
          item.enabled = !item.enabled;
          renderAlarms();
          persistState();
        }
      });
    });
  }

  // Alarm Modal Picker
  let editingAlarmId = null;
  let modalHour24 = 7;
  let modalMinute = 30;
  let modalDays = [false, true, true, true, true, true, false];

  function syncPickerDisplay() {
    const hInput = document.getElementById('picker-hour');
    const mInput = document.getElementById('picker-minute');
    const ampmBtn = document.getElementById('picker-ampm');
    if (appState.settings.use_24h) {
      hInput.value = String(modalHour24).padStart(2, '0');
      ampmBtn.classList.add('hidden');
    } else {
      const h12 = modalHour24 % 12 === 0 ? 12 : modalHour24 % 12;
      hInput.value = String(h12).padStart(2, '0');
      ampmBtn.textContent = modalHour24 >= 12 ? 'PM' : 'AM';
      ampmBtn.classList.remove('hidden');
    }
    mInput.value = String(modalMinute).padStart(2, '0');
  }

  function renderModalDays() {
    const wrap = document.getElementById('picker-days');
    const repeatCheckbox = document.getElementById('input-alarm-repeat');
    const repeatOn = repeatCheckbox.checked;
    const daysArr = langPack().dayLetters || ['S', 'M', 'T', 'W', 'T', 'F', 'S'];
    wrap.innerHTML = daysArr.map((d, idx) => {
      const active = repeatOn && modalDays[idx];
      return `<button type="button" data-day-idx="${idx}" data-active="${active ? 'true' : 'false'}" class="picker-day-btn">${d}</button>`;
    }).join('');
    wrap.querySelectorAll('[data-day-idx]').forEach(b => {
      b.addEventListener('click', () => {
        const idx = Number(b.dataset.dayIdx);
        if (!repeatCheckbox.checked) {
          modalDays = [false, false, false, false, false, false, false];
          modalDays[idx] = true;
          repeatCheckbox.checked = true;
        } else {
          modalDays[idx] = !modalDays[idx];
          if (!modalDays.some(Boolean)) {
            repeatCheckbox.checked = false;
          }
        }
        renderModalDays();
      });
    });
  }

  function openAlarmModal(alarmId = null) {
    editingAlarmId = alarmId;
    showFeedback('alarm-modal-feedback', '');
    sendIpc({ cmd: 'refresh_custom_sounds' });
    const existing = alarmId !== null ? appState.alarms.find(x => x.id === alarmId) : null;
    document.getElementById('alarm-modal-title').textContent = existing ? t('modalEditAlarm') : t('modalAddAlarm');
    document.getElementById('btn-delete-alarm').classList.toggle('hidden', !existing);
    populateSoundSelect(document.getElementById('input-alarm-sound'));

    if (existing) {
      const [hh, mm] = existing.time.split(':').map(Number);
      modalHour24 = Number.isFinite(hh) ? hh : 7;
      modalMinute = Number.isFinite(mm) ? mm : 0;
      modalDays = [...existing.days];
      document.getElementById('input-alarm-label').value = existing.label;
      document.getElementById('input-alarm-repeat').checked = existing.repeat;
      document.getElementById('input-alarm-sound').value = normalizeSoundId(existing.sound);
      document.getElementById('input-alarm-snooze').value = String(existing.snooze);
    } else {
      const now = new Date();
      modalHour24 = now.getHours();
      modalMinute = now.getMinutes();
      modalDays = [false, true, true, true, true, true, false];
      document.getElementById('input-alarm-label').value = t('modalDefaultAlarmName');
      document.getElementById('input-alarm-repeat').checked = true;
      document.getElementById('input-alarm-sound').value = normalizeSoundId(appState.settings.alarm_sound);
      document.getElementById('input-alarm-snooze').value = String(appState.settings.default_snooze_minutes);
    }
    syncPickerDisplay();
    renderModalDays();
    document.getElementById('alarm-modal-overlay').classList.remove('hidden');
  }

  function closeAlarmModal() {
    if (previewSource === 'modal') stopRustAudio();
    showFeedback('alarm-modal-feedback', '');
    document.getElementById('alarm-modal-overlay').classList.add('hidden');
  }

  document.querySelectorAll('[data-step-target]').forEach(btn => {
    btn.addEventListener('click', () => {
      const delta = Number(btn.dataset.step);
      if (btn.dataset.stepTarget === 'hour') modalHour24 = (modalHour24 + delta + 24) % 24;
      else modalMinute = (modalMinute + delta + 60) % 60;
      syncPickerDisplay();
    });
  });

  document.getElementById('picker-ampm').addEventListener('click', () => {
    modalHour24 = (modalHour24 + 12) % 24;
    syncPickerDisplay();
  });

  function parsePickerHour(rawValue) {
    const n = parseInt(rawValue, 10);
    if (Number.isNaN(n)) return;
    if (appState.settings.use_24h) modalHour24 = Math.max(0, Math.min(23, n));
    else {
      const clamped12 = Math.max(1, Math.min(12, n));
      const isPm = modalHour24 >= 12;
      modalHour24 = (clamped12 % 12) + (isPm ? 12 : 0);
    }
  }

  function parsePickerMinute(rawValue) {
    const n = parseInt(rawValue, 10);
    if (!Number.isNaN(n)) modalMinute = Math.max(0, Math.min(59, n));
  }

  const pickerHourEl = document.getElementById('picker-hour');
  const pickerMinuteEl = document.getElementById('picker-minute');

  pickerHourEl.addEventListener('focus', e => e.target.select());
  pickerHourEl.addEventListener('input', e => {
    const clean = e.target.value.replace(/\D/g, '').slice(0, 2);
    if (e.target.value !== clean) e.target.value = clean;
    if (clean.length > 0) parsePickerHour(clean);
  });
  pickerHourEl.addEventListener('change', e => {
    parsePickerHour(e.target.value);
    syncPickerDisplay();
  });
  pickerHourEl.addEventListener('blur', e => {
    parsePickerHour(e.target.value);
    syncPickerDisplay();
  });

  pickerMinuteEl.addEventListener('focus', e => e.target.select());
  pickerMinuteEl.addEventListener('input', e => {
    const clean = e.target.value.replace(/\D/g, '').slice(0, 2);
    if (e.target.value !== clean) e.target.value = clean;
    if (clean.length > 0) parsePickerMinute(clean);
  });
  pickerMinuteEl.addEventListener('change', e => {
    parsePickerMinute(e.target.value);
    syncPickerDisplay();
  });
  pickerMinuteEl.addEventListener('blur', e => {
    parsePickerMinute(e.target.value);
    syncPickerDisplay();
  });

  document.getElementById('input-alarm-repeat').addEventListener('change', e => {
    if (!e.target.checked) {
      modalDays = [false, false, false, false, false, false, false];
    } else if (!modalDays.some(Boolean)) {
      modalDays = [false, true, true, true, true, true, false];
    }
    renderModalDays();
  });
  document.getElementById('input-alarm-sound').addEventListener('change', e => {
    if (previewSource === 'modal') {
      sendIpc({
        cmd: 'audio_start_loop',
        sound: normalizeSoundId(e.target.value),
        volume: Number(appState.settings.alarm_volume || 80)
      });
    }
  });
  document.getElementById('btn-modal-preview-sound').addEventListener('click', () => {
    togglePreviewLoop('modal', document.getElementById('input-alarm-sound').value);
  });
  document.getElementById('btn-modal-open-sounds').addEventListener('click', () => {
    sendIpc({ cmd: 'open_sounds_folder' });
  });
  document.getElementById('btn-settings-open-sounds').addEventListener('click', () => {
    sendIpc({ cmd: 'open_sounds_folder' });
  });
  document.getElementById('btn-open-new-alarm').addEventListener('click', () => openAlarmModal(null));
  document.getElementById('btn-close-alarm-modal').addEventListener('click', closeAlarmModal);
  document.getElementById('btn-cancel-alarm-modal').addEventListener('click', closeAlarmModal);
  bindOverlayBackdropClose(document.getElementById('alarm-modal-overlay'), closeAlarmModal);

  document.getElementById('btn-delete-alarm').addEventListener('click', () => {
    if (editingAlarmId !== null) {
      appState.alarms = appState.alarms.filter(x => x.id !== editingAlarmId);
      closeAlarmModal();
      renderAlarms();
      persistState();
    }
  });

  function saveAlarmModal() {
    parsePickerHour(pickerHourEl.value);
    parsePickerMinute(pickerMinuteEl.value);
    syncPickerDisplay();
    showFeedback('alarm-modal-feedback', '');
    const time = `${String(modalHour24).padStart(2, '0')}:${String(modalMinute).padStart(2, '0')}`;
    const label = document.getElementById('input-alarm-label').value.trim() || t('modalDefaultAlarmName');
    const repeat = document.getElementById('input-alarm-repeat').checked;
    const sound = normalizeSoundId(document.getElementById('input-alarm-sound').value);
    const snooze = Number(document.getElementById('input-alarm-snooze').value);

    if (editingAlarmId === null && appState.alarms.length >= MAX_ALARMS) {
      showFeedback('alarm-modal-feedback', t('limitReachedErr', { n: MAX_ALARMS }));
      return;
    }

    const sameDays = (aDays, bDays) =>
      Array.isArray(aDays) && Array.isArray(bDays) && bDays.every((v, i) => Boolean(aDays[i]) === Boolean(v));
    const isDuplicate = appState.alarms.some(a => {
      if (editingAlarmId !== null && a.id === editingAlarmId) return false;
      if (a.time !== time || Boolean(a.repeat) !== Boolean(repeat)) return false;
      return !repeat || sameDays(a.days, modalDays);
    });
    if (isDuplicate) {
      showFeedback('alarm-modal-feedback', t('duplicateAlarmErr'));
      return;
    }

    if (editingAlarmId !== null) {
      const item = appState.alarms.find(x => x.id === editingAlarmId);
      if (item) {
        item.time = time;
        item.label = label;
        item.repeat = repeat;
        item.days = [...modalDays];
        item.sound = sound;
        item.snooze = snooze;
        item.enabled = true;
      }
    } else {
      appState.alarms.push({
        id: Date.now(),
        time,
        label,
        sound,
        repeat,
        days: [...modalDays],
        snooze,
        enabled: true,
        next: ''
      });
    }
    sortAlarmsByTime();
    closeAlarmModal();
    renderAlarms();
    persistState();
  }

  document.getElementById('btn-save-alarm-modal').addEventListener('click', saveAlarmModal);
  document.getElementById('alarm-modal-form').addEventListener('submit', e => {
    e.preventDefault();
    saveAlarmModal();
  });
  [pickerHourEl, pickerMinuteEl, document.getElementById('input-alarm-label')].forEach(el => {
    el.addEventListener('keydown', e => {
      if (e.key === 'Enter') {
        e.preventDefault();
        saveAlarmModal();
      }
    });
  });

  document.getElementById('btn-disable-all-alarms').addEventListener('click', () => {
    if (!appState.alarms.some(a => a.enabled)) return;
    appState.alarms.forEach(a => { a.enabled = false; });
    renderAlarms();
    persistState();
  });

  document.getElementById('btn-enable-all-alarms').addEventListener('click', () => {
    if (!appState.alarms.length || appState.alarms.every(a => a.enabled)) return;
    appState.alarms.forEach(a => { a.enabled = true; });
    renderAlarms();
    persistState();
  });

  // ================= WORLD CLOCK (CLEAN NATURAL EARTH 50m) =================
  const worldMapImg = new Image();
  worldMapImg.onload = () => drawDayNightCurve();
  worldMapImg.src = 'http://horus.localhost/world_map.png';

  const MAP_LAT_MAX = 85.0;
  const MAP_LAT_MIN = -58.0;
  const MAP_LAT_SPAN = MAP_LAT_MAX - MAP_LAT_MIN; // 143 deg

  function smoothstep(edge0, edge1, x) {
    const ratio = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
    return ratio * ratio * (3 - 2 * ratio);
  }

  function drawTeardropPin(ctx, tipX, tipY, fill, innerDot, shadowColor) {
    const r = 5.2;
    const cy = tipY - 11.5;
    ctx.save();
    ctx.shadowColor = shadowColor;
    ctx.shadowBlur = 6;
    ctx.shadowOffsetY = 2;
    ctx.beginPath();
    ctx.arc(tipX, cy, r, Math.PI * 0.8, Math.PI * 0.2, false);
    ctx.quadraticCurveTo(tipX + r * 0.55, tipY - 4.5, tipX, tipY);
    ctx.quadraticCurveTo(tipX - r * 0.55, tipY - 4.5, tipX - r * Math.cos(Math.PI * 0.2), cy + r * Math.sin(Math.PI * 0.2));
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.restore();

    ctx.beginPath();
    ctx.arc(tipX, cy, 2.0, 0, Math.PI * 2);
    ctx.fillStyle = innerDot;
    ctx.fill();
  }

  function drawDayNightCurve() {
    const canvas = document.getElementById('daynight-canvas');
    if (!canvas) return;
    const w = Math.max(320, canvas.clientWidth || 720);
    const aspect = 2560 / 1036;
    const h = Math.max(210, Math.min(310, Math.round(w / aspect)));
    const dpr = window.devicePixelRatio || 1;
    canvas.style.height = `${h}px`;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);

    const ctx = canvas.getContext('2d');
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
    const isLight = resolvedTheme() === 'light';

    if (worldMapImg.complete && worldMapImg.naturalWidth > 0) {
      const mapOff = document.createElement('canvas');
      mapOff.width = Math.max(1, Math.round(drawW * dpr));
      mapOff.height = Math.max(1, Math.round(drawH * dpr));
      const mctx = mapOff.getContext('2d');
      mctx.imageSmoothingEnabled = true;
      mctx.imageSmoothingQuality = 'high';
      mctx.drawImage(worldMapImg, 0, 0, mapOff.width, mapOff.height);
      mctx.globalCompositeOperation = 'source-in';
      mctx.fillStyle = isLight ? '#B7A796' : '#5E574F';
      mctx.fillRect(0, 0, mapOff.width, mapOff.height);
      ctx.drawImage(mapOff, drawX, drawY, drawW, drawH);
    }

    const lmW = 320;
    const lmH = 130;
    const lmCanvas = document.createElement('canvas');
    lmCanvas.width = lmW;
    lmCanvas.height = lmH;
    const lmCtx = lmCanvas.getContext('2d');
    const imgData = lmCtx.createImageData(lmW, lmH);
    const data = imgData.data;

    const baseNow = new Date(Date.now() + compareShiftHours * 3600000);
    const utcHour = baseNow.getUTCHours() + baseNow.getUTCMinutes() / 60;
    const sunLon = (12 - utcHour) * 15;
    const sunRad = (sunLon * Math.PI) / 180;
    const declRad = (15 * Math.PI) / 180;

    for (let py = 0; py < lmH; py++) {
      const yNorm = py / (lmH - 1);
      const lat = MAP_LAT_MAX - yNorm * MAP_LAT_SPAN;
      const latRad = (lat * Math.PI) / 180;
      const sinLat = Math.sin(latRad);
      const cosLat = Math.cos(latRad);
      const vFade = smoothstep(0.0, 0.08, yNorm) * smoothstep(1.0, 0.84, yNorm);

      for (let px = 0; px < lmW; px++) {
        const xNorm = px / (lmW - 1);
        const lon = xNorm * 360 - 180;
        const lonRad = (lon * Math.PI) / 180;
        const cosZ = sinLat * Math.sin(declRad) + cosLat * Math.cos(declRad) * Math.cos(lonRad - sunRad);
        const hFade = smoothstep(0.0, 0.06, xNorm) * smoothstep(1.0, 0.94, xNorm);
        const feather = vFade * hFade;

        const nightMix = 1 - smoothstep(-0.18, 0.22, cosZ);
        const dayGlow = smoothstep(0.25, 0.95, cosZ);
        const idx = (py * lmW + px) * 4;

        if (isLight) {
          if (nightMix > 0.01) {
            data[idx] = 38; data[idx + 1] = 29; data[idx + 2] = 20;
            data[idx + 3] = Math.round(nightMix * feather * 0.22 * 255);
          } else {
            data[idx] = 245; data[idx + 1] = 158; data[idx + 2] = 11;
            data[idx + 3] = Math.round(dayGlow * feather * 0.08 * 255);
          }
        } else {
          if (nightMix >= dayGlow) {
            data[idx] = 11; data[idx + 1] = 10; data[idx + 2] = 9;
            data[idx + 3] = Math.round(nightMix * feather * 0.62 * 255);
          } else {
            data[idx] = 255; data[idx + 1] = 210; data[idx + 2] = 155;
            data[idx + 3] = Math.round(dayGlow * feather * 0.11 * 255);
          }
        }
      }
    }
    lmCtx.putImageData(imgData, 0, 0);

    ctx.save();
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = 'high';
    ctx.drawImage(lmCanvas, drawX, drawY, drawW, drawH);
    ctx.restore();

    appState.world_cities.forEach(c => {
      const clampedLat = Math.max(MAP_LAT_MIN, Math.min(MAP_LAT_MAX, c.lat));
      const cx = drawX + ((c.lon + 180) / 360) * drawW;
      const cy = drawY + ((MAP_LAT_MAX - clampedLat) / MAP_LAT_SPAN) * drawH;

      const pinFill = c.local ? (isLight ? '#1C1917' : '#FAF7F2') : '#EA580C';
      const dotFill = c.local ? '#EA580C' : '#FFFFFF';
      drawTeardropPin(ctx, cx, cy, pinFill, dotFill, isLight ? 'rgba(0,0,0,0.22)' : 'rgba(0,0,0,0.55)');

      ctx.save();
      ctx.font = '600 11px Segoe UI, system-ui, sans-serif';
      ctx.textAlign = 'center';
      ctx.fillStyle = isLight ? '#1C1917' : '#FAF7F2';
      ctx.shadowColor = isLight ? 'rgba(255,255,255,0.75)' : 'rgba(0,0,0,0.85)';
      ctx.shadowBlur = 4;
      const labelX = Math.max(36, Math.min(w - 36, cx));
      const labelY = cy > 30 ? cy - 21 : cy + 14;
      ctx.fillText(cityShortName(c), labelX, labelY);
      ctx.restore();
    });
  }

  function renderCities() {
    const grid = document.getElementById('world-cities-grid');
    if (!grid) return;
    const loc = langPack().locale || 'en-US';
    const base = new Date(Date.now() + compareShiftHours * 3600000);
    const localCity = appState.world_cities.find(x => x.local) || appState.world_cities[0];
    const localOffsetH = localCity ? Math.round(localCity.offset_minutes / 60) : 0;

    grid.innerHTML = appState.world_cities.map(c => {
      let tz = c.tz;
      try {
        new Intl.DateTimeFormat(loc, { timeZone: tz });
      } catch (_) {
        tz = 'UTC';
      }
      const timeStr = new Intl.DateTimeFormat(loc, { timeZone: tz, hour: '2-digit', minute: '2-digit', hour12: !appState.settings.use_24h }).format(base);
      const dateStr = new Intl.DateTimeFormat(loc, { timeZone: tz, day: '2-digit', month: '2-digit', year: 'numeric' }).format(base);
      const hourNum = Number(new Intl.DateTimeFormat('en-US', { timeZone: tz, hour: '2-digit', hour12: false }).format(base));
      const isDay = hourNum >= 6 && hourNum < 18;
      const diff = Math.round(c.offset_minutes / 60) - localOffsetH;
      const diffLabel = c.local ? dateStr : `${dateStr}, ${diff >= 0 ? '+' + diff : diff} ${Math.abs(diff) === 1 ? t('hourSingular') : t('hourPlural')}`;
      const iconSvg = isDay
        ? `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#F59E0B" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>`
        : `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>`;
      return `
        <div class="card world-row">
          <div style="display:flex; align-items:center; gap:14px; min-width:0;">
            <span style="color:var(--muted); display:flex;">${iconSvg}</span>
            <span class="font-clock" style="font-size:20px; font-weight:700; min-width:78px;">${timeStr}</span>
            <span style="font-size:13px; font-weight:600; overflow:hidden; text-overflow:ellipsis; white-space:nowrap;">${escapeHtml(cityDisplayName(c))}</span>
          </div>
          <div style="display:flex; align-items:center; gap:10px;">
            <span style="font-size:12px; color:var(--muted);">${escapeHtml(diffLabel)}</span>
            ${c.local ? '' : `<button type="button" data-del-city="${escapeHtml(c.id)}" class="secondary-btn" style="padding:3px 8px; font-size:12px; border:none; background:transparent; color:var(--muted);">×</button>`}
          </div>
        </div>
      `;
    }).join('');

    grid.querySelectorAll('[data-del-city]').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.delCity;
        appState.world_cities = appState.world_cities.filter(c => c.id !== id);
        renderCities();
        drawDayNightCurve();
        persistState();
      });
    });
  }

  document.getElementById('world-offset-slider').addEventListener('input', e => {
    compareShiftHours = Number(e.target.value);
    document.getElementById('world-offset-readout').textContent = (compareShiftHours >= 0 ? '+' : '') + compareShiftHours + 'h';
    renderCities();
    drawDayNightCurve();
  });

  function openCityModal() {
    const existingIds = new Set(appState.world_cities.map(c => normalizeCityId(c.id)));
    const available = CITY_CATALOG.filter(c => !existingIds.has(c.id));
    const sel = document.getElementById('select-add-city');
    if (appState.world_cities.length >= MAX_WORLD_CITIES) {
      sel.innerHTML = `<option value="">${escapeHtml(t('worldLimitReached', { n: MAX_WORLD_CITIES }))}</option>`;
      document.getElementById('btn-confirm-add-city').disabled = true;
    } else if (!available.length) {
      sel.innerHTML = `<option value="">${escapeHtml(t('allCitiesAdded'))}</option>`;
      document.getElementById('btn-confirm-add-city').disabled = true;
    } else {
      sel.innerHTML = available.map(c => `<option value="${c.id}">${escapeHtml(cityShortName(c))} (${escapeHtml(c.tz)})</option>`).join('');
      document.getElementById('btn-confirm-add-city').disabled = false;
    }
    document.getElementById('city-modal-overlay').classList.remove('hidden');
  }

  document.getElementById('btn-open-add-city').addEventListener('click', openCityModal);
  document.getElementById('btn-close-city-modal').addEventListener('click', () => document.getElementById('city-modal-overlay').classList.add('hidden'));
  document.getElementById('btn-cancel-city-modal').addEventListener('click', () => document.getElementById('city-modal-overlay').classList.add('hidden'));
  bindOverlayBackdropClose(
    document.getElementById('city-modal-overlay'),
    () => document.getElementById('city-modal-overlay').classList.add('hidden')
  );
  document.getElementById('btn-confirm-add-city').addEventListener('click', () => {
    const id = document.getElementById('select-add-city').value;
    const found = CITY_CATALOG.find(c => c.id === id);
    if (found && !appState.world_cities.some(c => c.id === id)) {
      appState.world_cities.push({ ...found });
      renderCities();
      drawDayNightCurve();
      persistState();
    }
    document.getElementById('city-modal-overlay').classList.add('hidden');
  });

  // ================= SETTINGS SYNC =================
  function syncSettingsUI() {
    const s = appState.settings;
    document.getElementById('setting-language').value = s.language || 'en';
    document.querySelectorAll('[data-setting-h24]').forEach(b => {
      b.setAttribute('data-active', (b.dataset.settingH24 === 'true') === Boolean(s.use_24h) ? 'true' : 'false');
    });
    document.getElementById('setting-break-mins').value = String(s.break_minutes);
    document.getElementById('setting-skip-breaks').checked = Boolean(s.skip_breaks);
    document.getElementById('setting-focus-sound').checked = Boolean(s.focus_sound);

    populateSoundSelect(document.getElementById('setting-alarm-sound'));
    document.getElementById('setting-alarm-sound').value = normalizeSoundId(s.alarm_sound);

    document.getElementById('setting-volume').value = String(s.alarm_volume);
    document.getElementById('setting-volume-label').textContent = `${s.alarm_volume}%`;
    const ambVol = Number(s.ambient_volume ?? 35);
    const ambSlider = document.getElementById('focus-ambient-volume');
    const ambLabel = document.getElementById('focus-ambient-vol-label');
    if (ambSlider) ambSlider.value = String(ambVol);
    if (ambLabel) ambLabel.textContent = `${ambVol}%`;
    document.getElementById('setting-snooze-mins').value = String(s.default_snooze_minutes);
    document.getElementById('setting-bg-alarms').checked = Boolean(s.background_alarms);
    document.getElementById('setting-wake-screen').checked = Boolean(s.wake_screen);
    document.getElementById('setting-autostart').checked = Boolean(s.autostart_minimized);
    document.getElementById('setting-keep-tray').checked = Boolean(s.keep_in_tray);
  }

  function applyPrimaryCityForLang(lang) {
    const primaryId = lang === 'pt-BR' ? 'sao_paulo' : (lang === 'es' ? 'madrid' : (lang === 'fr' ? 'paris' : 'new_york'));
    const list = (appState.world_cities || []).map(c => ({ ...c, id: normalizeCityId(c.id), local: false }));
    const idx = list.findIndex(c => c.id === primaryId);
    let primaryCity;
    if (idx >= 0) {
      primaryCity = { ...list.splice(idx, 1)[0], local: true };
    } else {
      const preset = CITY_CATALOG.find(c => c.id === primaryId) || CITY_CATALOG[0];
      primaryCity = { ...preset, local: true };
    }
    appState.world_cities = [primaryCity, ...list];
  }

  document.getElementById('setting-language').addEventListener('change', e => {
    appState.settings.language = e.target.value;
    applyPrimaryCityForLang(appState.settings.language);
    applyLanguage();
    persistState();
  });

  document.querySelectorAll('[data-setting-theme]').forEach(b => {
    b.addEventListener('click', () => {
      appState.settings.theme = b.dataset.settingTheme;
      applyThemeDOM();
      persistState();
    });
  });

  document.querySelectorAll('[data-setting-h24]').forEach(b => {
    b.addEventListener('click', () => {
      appState.settings.use_24h = b.dataset.settingH24 === 'true';
      syncSettingsUI();
      renderAlarms();
      renderCities();
      persistState();
    });
  });

  document.getElementById('setting-break-mins').addEventListener('change', e => {
    appState.settings.break_minutes = Number(e.target.value);
    updateFocusDOM();
    persistState();
  });
  document.getElementById('setting-skip-breaks').addEventListener('change', e => {
    appState.settings.skip_breaks = e.target.checked;
    updateFocusDOM();
    persistState();
  });
  document.getElementById('setting-focus-sound').addEventListener('change', e => {
    appState.settings.focus_sound = e.target.checked;
    persistState();
  });
  document.getElementById('setting-alarm-sound').addEventListener('change', e => {
    appState.settings.alarm_sound = normalizeSoundId(e.target.value);
    if (previewSource === 'settings') {
      sendIpc({ cmd: 'audio_start_loop', sound: appState.settings.alarm_sound, volume: Number(appState.settings.alarm_volume) });
    }
    persistState();
  });
  document.getElementById('btn-preview-alarm-sound').addEventListener('click', () => {
    togglePreviewLoop('settings', document.getElementById('setting-alarm-sound').value);
  });
  document.getElementById('setting-volume').addEventListener('input', e => {
    const val = Number(e.target.value);
    appState.settings.alarm_volume = val;
    document.getElementById('setting-volume-label').textContent = `${val}%`;
    sendIpc({ cmd: 'audio_set_volume', volume: val });
  });
  document.getElementById('focus-ambient-volume').addEventListener('input', e => {
    const val = Number(e.target.value);
    appState.settings.ambient_volume = val;
    document.getElementById('focus-ambient-vol-label').textContent = `${val}%`;
    if (ambientNodes && ambientNodes.master) {
      ambientNodes.master.gain.value = ambientTargetGain();
    }
  });
  document.getElementById('focus-ambient-volume').addEventListener('change', persistState);
  document.getElementById('setting-volume').addEventListener('change', persistState);
  document.getElementById('setting-snooze-mins').addEventListener('change', e => {
    appState.settings.default_snooze_minutes = Number(e.target.value);
    persistState();
  });
  document.getElementById('setting-bg-alarms').addEventListener('change', e => {
    appState.settings.background_alarms = e.target.checked;
    persistState();
  });
  document.getElementById('setting-wake-screen').addEventListener('change', e => {
    appState.settings.wake_screen = e.target.checked;
    persistState();
  });
  document.getElementById('setting-autostart').addEventListener('change', e => {
    appState.settings.autostart_minimized = e.target.checked;
    persistState();
  });
  document.getElementById('setting-keep-tray').addEventListener('change', e => {
    appState.settings.keep_in_tray = e.target.checked;
    persistState();
  });

  function renderUpdateBanner() {
    const banner = document.getElementById('global-update-banner');
    const titleEl = document.getElementById('global-update-title');
    const notesEl = document.getElementById('global-update-notes');
    const statusEl = document.getElementById('update-status-text');
    const settingsDlBtn = document.getElementById('btn-settings-download-update');
    if (!lastUpdateInfo) {
      if (statusEl) statusEl.textContent = t('licenseBadge');
      return;
    }

    if (lastUpdateInfo.status === 'available') {
      const ver = String(lastUpdateInfo.latest_version || '1.0.2');
      const notes = String(lastUpdateInfo.release_notes || '').trim();
      if (titleEl) titleEl.textContent = t('updateAvailableTitle', { v: ver });
      if (notesEl) notesEl.textContent = notes || t('updateAvailableBanner', { v: ver });
      if (banner && !lastUpdateInfo.dismissed) banner.classList.remove('hidden');
      if (statusEl) statusEl.textContent = t('updateAvailableBanner', { v: ver });
      if (settingsDlBtn) settingsDlBtn.classList.remove('hidden');
    } else if (!lastUpdateInfo.silent && lastUpdateInfo.status === 'up_to_date') {
      if (banner) banner.classList.add('hidden');
      if (settingsDlBtn) settingsDlBtn.classList.add('hidden');
      if (statusEl) statusEl.textContent = t('updateUpToDate', { v: String(lastUpdateInfo.current_version || '1.0.2') });
    } else if (!lastUpdateInfo.silent && lastUpdateInfo.status === 'error') {
      if (banner) banner.classList.add('hidden');
      if (settingsDlBtn) settingsDlBtn.classList.add('hidden');
      if (statusEl) statusEl.textContent = t('updateErrorOffline');
    }
  }

  document.getElementById('btn-check-updates').addEventListener('click', () => {
    const btn = document.getElementById('btn-check-updates');
    const statusEl = document.getElementById('update-status-text');
    if (btn) btn.disabled = true;
    if (statusEl) statusEl.textContent = t('checkingUpdates');
    sendIpc({ cmd: 'check_updates', silent: false });
  });
  document.getElementById('btn-dismiss-update-banner').addEventListener('click', () => {
    if (lastUpdateInfo) lastUpdateInfo.dismissed = true;
    document.getElementById('global-update-banner').classList.add('hidden');
  });
  function setUpdateDownloadButtons(disabled, labelKey) {
    const bannerBtn = document.getElementById('btn-banner-download-update');
    const settingsBtn = document.getElementById('btn-settings-download-update');
    const checkBtn = document.getElementById('btn-check-updates');
    const label = t(labelKey || 'updateDownloadBtn');
    if (bannerBtn) {
      bannerBtn.disabled = disabled;
      bannerBtn.textContent = label;
    }
    if (settingsBtn) {
      settingsBtn.disabled = disabled;
      settingsBtn.textContent = label;
    }
    if (checkBtn) checkBtn.disabled = disabled;
  }

  function startUpdateDownload() {
    if (!lastUpdateInfo) return;
    const dlUrl = String(lastUpdateInfo.download_url || '').trim();
    const sumUrl = String(lastUpdateInfo.checksum_url || '').trim();
    const installerName = String(lastUpdateInfo.installer_name || '').trim();
    if (dlUrl && sumUrl && installerName) {
      setUpdateDownloadButtons(true, 'updateDownloadingBtn');
      const msg = t('updateDownloading', { name: installerName });
      const statusEl = document.getElementById('update-status-text');
      const notesEl = document.getElementById('global-update-notes');
      if (statusEl) statusEl.textContent = msg;
      if (notesEl) notesEl.textContent = msg;
      sendIpc({
        cmd: 'download_and_install_update',
        download_url: dlUrl,
        checksum_url: sumUrl,
        installer_name: installerName
      });
    } else if (dlUrl || lastUpdateInfo.release_url) {
      sendIpc({ cmd: 'open_external_url', url: dlUrl || String(lastUpdateInfo.release_url) });
    }
  }

  document.getElementById('btn-banner-download-update').addEventListener('click', startUpdateDownload);
  document.getElementById('btn-settings-download-update').addEventListener('click', startUpdateDownload);
  document.getElementById('btn-banner-release-notes').addEventListener('click', () => {
    if (lastUpdateInfo && lastUpdateInfo.release_url) {
      sendIpc({ cmd: 'open_external_url', url: lastUpdateInfo.release_url });
    }
  });

  window.__horusUpdateDownloadStatus = st => {
    if (!st) return;
    const stage = String(st.stage || '');
    const errCode = String(st.error_code || '');
    const name = String(st.installer_name || (lastUpdateInfo && lastUpdateInfo.installer_name) || 'HorusSetup.exe');
    const statusEl = document.getElementById('update-status-text');
    const notesEl = document.getElementById('global-update-notes');

    let msg = '';
    if (stage === 'downloading') {
      setUpdateDownloadButtons(true, 'updateDownloadingBtn');
      msg = t('updateDownloading', { name });
    } else if (stage === 'verifying') {
      setUpdateDownloadButtons(true, 'updateDownloadingBtn');
      msg = t('updateVerifying');
    } else if (stage === 'launching') {
      setUpdateDownloadButtons(true, 'updateDownloadingBtn');
      msg = t('updateLaunching');
    } else if (stage === 'error') {
      setUpdateDownloadButtons(false, 'updateDownloadBtn');
      msg = errCode === 'checksum_mismatch' ? t('updateErrorChecksum') : t('updateErrorDownload');
    }
    if (msg) {
      if (statusEl) statusEl.textContent = msg;
      if (notesEl) notesEl.textContent = msg;
    }
  };

  window.__horusUpdateResult = res => {
    const btn = document.getElementById('btn-check-updates');
    if (btn) btn.disabled = false;
    if (!res) return;
    lastUpdateInfo = { ...res, dismissed: false };
    renderUpdateBanner();
  };

  // ================= RINGING MODE (--ring-alarm) =================
  function setupRingView() {
    const alarm = appState.alarms.find(a => a.id === ringAlarmId) || appState.alarms[0] || {
      id: ringAlarmId || 1,
      time: '06:30',
      label: t('modalDefaultAlarmName'),
      sound: appState.settings.alarm_sound,
      snooze: appState.settings.default_snooze_minutes
    };

    document.getElementById('stage-desktop').classList.add('hidden');
    document.getElementById('stage-mini').classList.add('hidden');
    document.getElementById('btn-win-min').classList.add('hidden');
    document.getElementById('btn-win-max').classList.add('hidden');
    document.getElementById('window-title-label').textContent = t('ringWindowTitle');

    const ringStage = document.getElementById('stage-ring');
    ringStage.classList.remove('hidden');

    document.getElementById('ring-time').textContent = formatAlarmTime(alarm.time);
    document.getElementById('ring-label').textContent = alarm.label;
    document.getElementById('ring-sound-badge').textContent = t('ringTonePrefix', { name: chimeName(alarm.sound) });

    const snoozeMins = Number(alarm.snooze || appState.settings.default_snooze_minutes || 10);
    const btnSnooze = document.getElementById('btn-ring-snooze');
    if (snoozeMins <= 0) {
      btnSnooze.classList.add('hidden');
    } else {
      btnSnooze.classList.remove('hidden');
      btnSnooze.textContent = snoozeMins === 60 ? t('ringSnoozeHour') : t('ringSnoozeMins', { m: snoozeMins });
      btnSnooze.onclick = () => {
        ringStage.classList.add('ring-leaving');
        sendIpc({ cmd: 'ring_snooze', alarm_id: alarm.id, minutes: snoozeMins });
      };
    }
    document.getElementById('btn-ring-dismiss').onclick = () => {
      ringStage.classList.add('ring-leaving');
      sendIpc({ cmd: 'ring_dismiss', alarm_id: alarm.id });
    };
  }

  window.__horusReceiveState = payload => {
    if (!payload) return;
    if (Array.isArray(payload.custom_sounds)) {
      customSounds = payload.custom_sounds;
    }
    if (payload.state) {
      appState = payload.state;
      if (Array.isArray(appState.world_cities)) {
        appState.world_cities = appState.world_cities.map(c => ({ ...c, id: normalizeCityId(c.id) }));
      }
    }
    if (payload.system_theme) systemTheme = payload.system_theme;
    if (payload.mode) appMode = payload.mode;
    ringAlarmId = payload.ring_alarm_id ?? null;

    applyThemeDOM();
    syncSettingsUI();
    applyLanguage();

    if (appMode !== 'ring') {
      drawDayNightCurve();
    }
  };

  window.addEventListener('focus', () => {
    if (appMode === 'normal') sendIpc({ cmd: 'refresh_custom_sounds' });
  });
  window.addEventListener('resize', drawDayNightCurve);
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape') {
      closeAlarmModal();
      document.getElementById('city-modal-overlay').classList.add('hidden');
    }
  });

  applyThemeDOM();
  syncSettingsUI();
  applyLanguage();
  sendIpc({ cmd: 'ready' });
})();
