// ═══════════════════════════════════════════════════════════════════════════
// NANOsphere [BETA V0.1] — Frontend Application
// ═══════════════════════════════════════════════════════════════════════════

const { invoke } = window.__TAURI__.core;
const { appWindow } = window.__TAURI__.window;

// ── State ─────────────────────────────────────────────────────────────────
let currentProfile = 'TURBO';
let currentMode = 'CHAT';
let isGenerating = false;
let startTime = Date.now();

// ── DOM Elements ──────────────────────────────────────────────────────────
const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => document.querySelectorAll(sel);

const bootScreen = $('#boot-screen');
const bootLog = $('#boot-log');
const bootProgressBar = $('#boot-progress-bar');
const app = $('#app');
const chatMessages = $('#chat-messages');
const chatInput = $('#chat-input');
const btnSend = $('#btn-send');
const btnClear = $('#btn-clear');
const profileBtns = $$('.profile-btn');
const modeBtns = $$('.mode-btn');
const faceEyeLeft = $('#face-eye-left');
const faceEyeRight = $('#face-eye-right');
const faceMouth = $('#face-mouth');
const faceJson = $('#face-json');

// ── Boot Sequence ─────────────────────────────────────────────────────────
const bootLines = [
  { text: '[BOOT] NANOsphere kernel v0.1.0 loading...', cls: 'info' },
  { text: '[MEM]  Scanning RAM: 8192 MB available', cls: 'ok' },
  { text: '[CPU]  Intel Core i3-4xxx detected (2C/4T)', cls: 'ok' },
  { text: '[CPU]  AVX2: supported | SSE4.2: supported', cls: 'ok' },
  { text: '[GPU]  HD Graphics 4400 — offload DISABLED', cls: 'warn' },
  { text: '[LLM]  llama.cpp runtime: not loaded (simulation mode)', cls: 'warn' },
  { text: '[MOE]  Expert routing engine initialized', cls: 'ok' },
  { text: '[KV]   Cache allocator: q4_0 @ 128 MB', cls: 'ok' },
  { text: '[ATT]  Hybrid attention: 7:1 local/global ratio', cls: 'ok' },
  { text: '[PROF] Loading profiles: ECO | TURBO | ABSOLUTE | MATRIX', cls: 'info' },
  { text: '[UI]   CRT overlay: active | Scanlines: enabled', cls: 'ok' },
  { text: '[SYS]  All systems nominal. Launching interface...', cls: 'ok' },
];

async function runBootSequence() {
  for (let i = 0; i < bootLines.length; i++) {
    const line = bootLines[i];
    const el = document.createElement('div');
    el.className = 'log-line';

    const span = document.createElement('span');
    span.className = line.cls;
    span.textContent = line.text;

    el.appendChild(span);
    bootLog.appendChild(el);
    bootProgressBar.style.width = `${((i + 1) / bootLines.length) * 100}%`;
    await sleep(120 + Math.random() * 80);
  }
  await sleep(400);
  bootScreen.classList.add('fade-out');
  await sleep(500);
  bootScreen.style.display = 'none';
  app.classList.remove('hidden');
  chatInput.focus();
  startUptimeTicker();
}

// ── Profile Management ────────────────────────────────────────────────────
async function setProfile(profile) {
  currentProfile = profile;
  await invoke('set_profile', { profile });

  profileBtns.forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.profile === profile);
  });

  document.body.className = `profile-${profile.toLowerCase()}`;
  updateConfigDisplay();
  updateFaceState();
}

function updateConfigDisplay() {
  const configs = {
    ECO: { ctx: '1024', cache: 'q4_0', experts: '1', flash: 'OFF', temp: '0.6' },
    TURBO: { ctx: '4096', cache: 'q8_0', experts: '4', flash: 'ON', temp: '0.7' },
    ABSOLUTE: { ctx: '4096', cache: 'f16', experts: '6', flash: 'ON', temp: '1.35' },
    MATRIX: { ctx: '2048', cache: 'q5_1', experts: '3', flash: 'ON', temp: '0.8' },
  };
  const cfg = configs[currentProfile];
  $('#cfg-ctx').textContent = cfg.ctx;
  $('#cfg-cache').textContent = cfg.cache;
  $('#cfg-experts').textContent = cfg.experts;
  $('#cfg-flash').textContent = cfg.flash;
  $('#cfg-temp').textContent = cfg.temp;
}

// ── Mode Management ───────────────────────────────────────────────────────
async function setMode(mode) {
  currentMode = mode;
  await invoke('set_mode', { mode });
  modeBtns.forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.mode === mode);
  });
  updateFaceState();
}

// ── Chat ──────────────────────────────────────────────────────────────────
async function sendMessage() {
  const text = chatInput.value.trim();
  if (!text || isGenerating) return;

  isGenerating = true;
  btnSend.disabled = true;
  chatInput.value = '';
  autoResizeInput();

  appendMessage('user', text);
  const typingEl = appendTypingIndicator();

  try {
    const response = await invoke('send_message', { message: text });
    typingEl.remove();
    appendMessage('assistant', response.content);
    syncFaceStateFromResponse(response.content);
    refreshStats();
  } catch (e) {
    typingEl.remove();
    appendSystemMessage(`Error: ${e}`);
  }

  isGenerating = false;
  btnSend.disabled = false;
  chatInput.focus();
}

function appendMessage(role, content) {
  const div = document.createElement('div');
  div.className = `message ${role}`;

  const header = document.createElement('div');
  header.className = 'msg-header';
  header.textContent = role === 'user' ? 'YOU' : 'NANOSPHERE';

  const body = document.createElement('div');
  body.className = 'msg-content';
  body.appendChild(renderMarkdown(content));

  div.appendChild(header);
  div.appendChild(body);
  chatMessages.appendChild(div);
  scrollToBottom();
}

function appendSystemMessage(text) {
  const div = document.createElement('div');
  div.className = 'system-message';

  const header = document.createElement('div');
  header.className = 'msg-header';
  header.textContent = 'SYSTEM';

  const body = document.createElement('div');
  body.className = 'msg-content';
  body.textContent = text;

  div.appendChild(header);
  div.appendChild(body);
  chatMessages.appendChild(div);
  scrollToBottom();
}

function appendTypingIndicator() {
  const div = document.createElement('div');
  div.className = 'message assistant';
  div.innerHTML = `
    <div class="msg-header">NANOSPHERE</div>
    <div class="msg-content typing-indicator">
      <span></span><span></span><span></span>
    </div>
  `;
  chatMessages.appendChild(div);
  scrollToBottom();
  return div;
}

function scrollToBottom() {
  chatMessages.scrollTop = chatMessages.scrollHeight;
}

// ── Markdown Renderer ─────────────────────────────────────────────────────
function renderMarkdown(text) {
  const fragment = document.createDocumentFragment();
  const lines = text.split('\n');

  let inCodeBlock = false;
  let codeLang = '';
  let codeLines = [];
  let listItems = [];
  let paragraphLines = [];

  const flushParagraph = () => {
    if (!paragraphLines.length) return;
    const paragraph = document.createElement('div');
    paragraph.className = 'markdown-paragraph';
    appendInlineNodes(paragraph, paragraphLines.join('\n'));
    fragment.appendChild(paragraph);
    paragraphLines = [];
  };

  const flushList = () => {
    if (!listItems.length) return;
    const ul = document.createElement('ul');
    for (const item of listItems) {
      const li = document.createElement('li');
      appendInlineNodes(li, item);
      ul.appendChild(li);
    }
    fragment.appendChild(ul);
    listItems = [];
  };

  const flushCodeBlock = () => {
    const pre = document.createElement('pre');
    const code = document.createElement('code');
    if (codeLang) code.className = `lang-${codeLang}`;
    code.textContent = codeLines.join('\n').trimEnd();
    pre.appendChild(code);
    fragment.appendChild(pre);
    codeLines = [];
    codeLang = '';
  };

  for (const line of lines) {
    const voiceMatch = line.match(/^\[NANOSPHERE_VOICE:\s*"(.+?)"\]$/);

    if (inCodeBlock) {
      if (line.startsWith('```')) {
        inCodeBlock = false;
        flushCodeBlock();
      } else {
        codeLines.push(line);
      }
      continue;
    }

    if (line.startsWith('```')) {
      flushParagraph();
      flushList();
      inCodeBlock = true;
      codeLang = line.slice(3).trim();
      continue;
    }

    if (voiceMatch) {
      flushParagraph();
      flushList();
      const voiceTag = document.createElement('div');
      voiceTag.className = 'voice-tag';
      voiceTag.textContent = `VOICE: ${voiceMatch[1]}`;
      fragment.appendChild(voiceTag);
      continue;
    }

    if (/^- /.test(line)) {
      flushParagraph();
      listItems.push(line.replace(/^- /, ''));
      continue;
    }

    if (!line.trim()) {
      flushParagraph();
      flushList();
      fragment.appendChild(document.createElement('br'));
      continue;
    }

    flushList();
    paragraphLines.push(line);
  }

  flushParagraph();
  flushList();

  if (inCodeBlock && codeLines.length) {
    flushCodeBlock();
  }

  return fragment;
}

function appendInlineNodes(container, text) {
  const parts = text.split(/(`[^`]+`|\*\*[^*]+\*\*|\*[^*]+\*|\[NANOSPHERE_VOICE:\s*".+?"\])/g).filter(Boolean);

  for (const part of parts) {
    if (part.startsWith('`') && part.endsWith('`')) {
      const code = document.createElement('code');
      code.textContent = part.slice(1, -1);
      container.appendChild(code);
      continue;
    }

    if (part.startsWith('**') && part.endsWith('**')) {
      const strong = document.createElement('strong');
      strong.textContent = part.slice(2, -2);
      container.appendChild(strong);
      continue;
    }

    if (part.startsWith('*') && part.endsWith('*') && !part.startsWith('**')) {
      const em = document.createElement('em');
      em.textContent = part.slice(1, -1);
      container.appendChild(em);
      continue;
    }

    const voiceMatch = part.match(/^\[NANOSPHERE_VOICE:\s*"(.+?)"\]$/);
    if (voiceMatch) {
      const voiceTag = document.createElement('span');
      voiceTag.className = 'voice-inline';
      voiceTag.textContent = `VOICE: ${voiceMatch[1]}`;
      container.appendChild(voiceTag);
      continue;
    }

    container.appendChild(document.createTextNode(part));
  }
}

// ── Session Stats ─────────────────────────────────────────────────────────
async function refreshStats() {
  try {
    const stats = await invoke('get_stats');
    $('#stat-msgs').textContent = stats.messages;
    $('#stat-tokens').textContent = stats.tokens_generated;
    $('#stat-tps').textContent = `${stats.throughput_tok_s.toFixed(1)} tok/s`;
    $('#stat-ram').textContent = `${stats.ram_cache_mb.toFixed(0)} MB`;
  } catch (e) {
    console.error('Failed to refresh stats:', e);
  }
}

function startUptimeTicker() {
  setInterval(() => {
    const elapsed = Math.floor((Date.now() - startTime) / 1000);
    const h = String(Math.floor(elapsed / 3600)).padStart(2, '0');
    const m = String(Math.floor((elapsed % 3600) / 60)).padStart(2, '0');
    const s = String(elapsed % 60).padStart(2, '0');
    $('#stat-uptime').textContent = `${h}:${m}:${s}`;
  }, 1000);
}

// ── Clear Session ─────────────────────────────────────────────────────────
async function clearSession() {
  await invoke('clear_history');
  chatMessages.innerHTML = '';

  appendSystemMessage('Session cleared. NANOsphere [BETA V0.1] ready.');
  updateFaceState('Watch', 'Smile');
  refreshStats();
  startTime = Date.now();
}

// ── Input Handling ────────────────────────────────────────────────────────
function autoResizeInput() {
  chatInput.style.height = 'auto';
  chatInput.style.height = `${Math.min(chatInput.scrollHeight, 120)}px`;
}

// ── Event Listeners ───────────────────────────────────────────────────────
profileBtns.forEach((btn) => {
  btn.addEventListener('click', () => setProfile(btn.dataset.profile));
});

modeBtns.forEach((btn) => {
  btn.addEventListener('click', () => setMode(btn.dataset.mode));
});

btnSend.addEventListener('click', sendMessage);
btnClear.addEventListener('click', clearSession);

chatInput.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault();
    sendMessage();
  }
});

chatInput.addEventListener('input', autoResizeInput);

// Title bar controls
$('#btn-minimize')?.addEventListener('click', () => appWindow?.minimize());
$('#btn-maximize')?.addEventListener('click', () => appWindow?.toggleMaximize());
$('#btn-close')?.addEventListener('click', () => appWindow?.close());

// ── Utilities ─────────────────────────────────────────────────────────────
function updateFaceState(eyes, mouth) {
  const resolved = resolveFaceState(eyes, mouth);

  faceEyeLeft.textContent = resolved.eyesGlyph;
  faceEyeRight.textContent = resolved.eyesGlyph;
  faceMouth.textContent = resolved.mouth;
  faceJson.textContent = JSON.stringify(
    { Eyes: resolved.eyes, Mouth: resolved.mouth },
    null,
    0
  );
}

function resolveFaceState(eyes, mouth) {
  if (eyes && mouth) {
    return {
      eyes,
      mouth,
      eyesGlyph: faceGlyphForEyes(eyes),
    };
  }

  const states = {
    ECO: { eyes: 'Watch', mouth: currentMode === 'TALK' ? 'Talk_Fast' : 'Smile' },
    TURBO: { eyes: 'Watch', mouth: currentMode === 'TALK' ? 'Talk_Fast' : 'Smile' },
    ABSOLUTE: { eyes: 'Squint', mouth: currentMode === 'TALK' ? 'Talk_Fast' : 'Sigh' },
    MATRIX: { eyes: 'Blink', mouth: currentMode === 'TALK' ? 'Talk_Fast' : 'Smile' },
  };

  const state = states[currentProfile] || states.TURBO;
  return {
    eyes: state.eyes,
    mouth: state.mouth,
    eyesGlyph: faceGlyphForEyes(state.eyes),
  };
}

function faceGlyphForEyes(eyes) {
  if (eyes === 'Blink') return '◕';
  if (eyes === 'Squint') return '≖';
  return '•';
}

function syncFaceStateFromResponse(content) {
  const match = content.match(/\[FACE_STATE:\s*(\{[\s\S]*?\})\s*\]/);
  if (!match) {
    updateFaceState();
    return;
  }

  try {
    const parsed = JSON.parse(match[1]);
    updateFaceState(parsed.Eyes, parsed.Mouth);
  } catch {
    updateFaceState();
  }
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

// ── Init ──────────────────────────────────────────────────────────────────
document.addEventListener('DOMContentLoaded', () => {
  runBootSequence();
  setProfile('TURBO');
  updateFaceState();
});
