(() => {
  const THEME_KEY = "homeos_theme";
  const STORE_KEY = "homeos_pages_vault_v2";
  const REMOTE_CFG_KEY = "homeos_remote_cfg";
  const VERSION = "1.26.12";

  const state = {
    mode: "local",
    remoteBase: "",
    remoteToken: "",
    user: { id: 0, username: "admin", display_name: "admin", gender: "unspecified", avatar: "preset:n_star", party_side: "side_a", is_admin: true },
    tab: "overview",
    subtabs: { finance: "fin-tx", invest: "inv-holdings", decisions: "dec-matrix" },
    accounts: [],
    holdings: [],
    decisions: [],
    resources: [],
    targets: [],
    projects: [],
    activeProjectId: null,
    activeProjectDetail: null,
    familyMembers: [],
    llmProfiles: [],
    disputes: [],
    activeDisputeId: null,
    activeDisputeDetail: null,
    activeRulingIdx: 0,
    settings: {},
  };

  const GENDER_META = { male: ["男 ♂", "gender-male"], female: ["女 ♀", "gender-female"], other: ["其他", "gender-other"], unspecified: ["保密", "gender-other"] };
  const AVATAR_PRESETS = [
    { id: "preset:m_gentleman", label: "绅士蓝", g: "male", bg: ["#0284c7", "#38bdf8"], body: `<circle cx="32" cy="56" r="18" fill="#1e293b"/><path d="M26 42l6 8 6-8z" fill="#f8fafc"/><path d="M31 48h2l1 9h-4z" fill="#0ea5e9"/><circle cx="32" cy="28" r="12" fill="#fed7aa"/><path d="M20 26c0-9 6-14 12-14s12 5 12 14c-2-5-7-7-12-7s-10 2-12 7z" fill="#1e293b"/><circle cx="28" cy="28" r="1.5" fill="#1e293b"/><circle cx="36" cy="28" r="1.5" fill="#1e293b"/><path d="M28 33c2 2 6 2 8 0" stroke="#9a3412" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:m_tech", label: "极客眼镜", g: "male", bg: ["#0f766e", "#2dd4bf"], body: `<circle cx="32" cy="56" r="18" fill="#334155"/><circle cx="32" cy="28" r="12" fill="#fde68a"/><path d="M19 25c2-9 7-13 13-13s12 4 13 13c-3-4-8-6-13-6s-9 2-13 6z" fill="#0f172a"/><rect x="23" y="25" width="7" height="5" rx="2" fill="none" stroke="#0f172a" stroke-width="1.8"/><rect x="34" y="25" width="7" height="5" rx="2" fill="none" stroke="#0f172a" stroke-width="1.8"/><path d="M30 27.5h4" stroke="#0f172a" stroke-width="1.6"/><path d="M28.5 34c2 1.8 5 1.8 7 0" stroke="#9a3412" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:m_warm", label: "暖阳先生", g: "male", bg: ["#d97706", "#fbbf24"], body: `<circle cx="32" cy="56" r="18" fill="#0f766e"/><circle cx="32" cy="28" r="12" fill="#fed7aa"/><path d="M20 27c0-9 5-15 12-15s12 6 12 15c-3-6-7-8-12-8s-9 2-12 8z" fill="#78350f"/><circle cx="28" cy="28.5" r="1.6" fill="#451a03"/><circle cx="36" cy="28.5" r="1.6" fill="#451a03"/><circle cx="25" cy="31.5" r="2" fill="#fb7185" opacity="0.45"/><circle cx="39" cy="31.5" r="2" fill="#fb7185" opacity="0.45"/><path d="M28 33.5c2.2 2.2 5.8 2.2 8 0" stroke="#7c2d12" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:m_outdoor", label: "活力少年", g: "male", bg: ["#2563eb", "#60a5fa"], body: `<circle cx="32" cy="56" r="18" fill="#1d4ed8"/><circle cx="32" cy="29" r="11.5" fill="#ffedd5"/><path d="M19 25c1-8 7-12 13-12s12 4 13 12z" fill="#ef4444"/><rect x="20" y="22" width="24" height="4" rx="2" fill="#dc2626"/><circle cx="28" cy="29" r="1.5" fill="#1e293b"/><circle cx="36" cy="29" r="1.5" fill="#1e293b"/><path d="M28 34c2 2 6 2 8 0" stroke="#9a3412" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:f_elegant", label: "优雅玫瑰", g: "female", bg: ["#db2777", "#f472b6"], body: `<path d="M16 44c0-18 6-32 16-32s16 14 16 32z" fill="#4c1d95"/><circle cx="32" cy="56" r="18" fill="#be185d"/><circle cx="32" cy="28" r="11.5" fill="#ffedd5"/><path d="M20 26c2-8 7-12 12-12s10 4 12 12c-4-4-8-5-12-5s-8 1-12 5z" fill="#3b0764"/><circle cx="28" cy="28.5" r="1.5" fill="#312e81"/><circle cx="36" cy="28.5" r="1.5" fill="#312e81"/><circle cx="24.5" cy="31.5" r="2" fill="#fda4af" opacity="0.65"/><circle cx="39.5" cy="31.5" r="2" fill="#fda4af" opacity="0.65"/><path d="M28.5 34c2 1.8 5 1.8 7 0" stroke="#be123c" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:f_bloom", label: "甜美丸子头", g: "female", bg: ["#e11d48", "#fb7185"], body: `<circle cx="32" cy="12" r="6.5" fill="#451a03"/><circle cx="32" cy="56" r="18" fill="#ec4899"/><circle cx="32" cy="29" r="12" fill="#ffedd5"/><path d="M20 27c1-8 6-12 12-12s11 4 12 12c-4-4-8-5-12-5s-8 1-12 5z" fill="#451a03"/><circle cx="28" cy="29" r="1.6" fill="#451a03"/><circle cx="36" cy="29" r="1.6" fill="#451a03"/><circle cx="24" cy="32" r="2.2" fill="#f43f5e" opacity="0.45"/><circle cx="40" cy="32" r="2.2" fill="#f43f5e" opacity="0.45"/><path d="M28.5 34c2 2 5 2 7 0" stroke="#be123c" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:f_sunny", label: "元气短发", g: "female", bg: ["#f97316", "#fb923c"], body: `<circle cx="32" cy="26" r="14" fill="#7c2d12"/><circle cx="32" cy="56" r="18" fill="#fef3c7"/><circle cx="32" cy="29" r="11.5" fill="#ffedd5"/><path d="M20 27c3-6 7-8 12-8s9 2 12 8c-4-2-8-3-12-3s-8 1-12 3z" fill="#7c2d12"/><circle cx="28" cy="29" r="1.5" fill="#431407"/><circle cx="36" cy="29" r="1.5" fill="#431407"/><path d="M28 34c2 2.2 6 2.2 8 0" stroke="#c2410c" stroke-width="1.8" fill="none" stroke-linecap="round"/>` },
    { id: "preset:f_art", label: "知性文艺", g: "female", bg: ["#7c3aed", "#c084fc"], body: `<path d="M17 45c0-18 6-31 15-31s15 13 15 31z" fill="#1e1b4b"/><circle cx="32" cy="56" r="18" fill="#6d28d9"/><circle cx="32" cy="28" r="11.5" fill="#fef2f2"/><path d="M20 26c2-7 7-11 12-11s10 4 12 11c-4-4-8-5-12-5s-8 1-12 5z" fill="#1e1b4b"/><circle cx="27.5" cy="28.5" r="3.6" fill="none" stroke="#312e81" stroke-width="1.6"/><circle cx="36.5" cy="28.5" r="3.6" fill="none" stroke="#312e81" stroke-width="1.6"/><path d="M31.1 28.5h1.8" stroke="#312e81" stroke-width="1.6"/><path d="M28.5 34.5c2 1.8 5 1.8 7 0" stroke="#9d174d" stroke-width="1.7" fill="none" stroke-linecap="round"/>` },
    { id: "preset:n_cat", label: "治愈橘猫", g: "other", bg: ["#f59e0b", "#fcd34d"], body: `<polygon points="18,16 25,24 17,30" fill="#ea580c"/><polygon points="46,16 39,24 47,30" fill="#ea580c"/><circle cx="32" cy="35" r="16" fill="#fb923c"/><ellipse cx="32" cy="40" rx="8" ry="6" fill="#ffedd5"/><circle cx="26" cy="32" r="2.2" fill="#1e293b"/><circle cx="38" cy="32" r="2.2" fill="#1e293b"/><polygon points="32,37 30,35 34,35" fill="#f43f5e"/><path d="M28 40c2 2 4 0 4-2 0 2 2 4 4 2" stroke="#7c2d12" stroke-width="1.6" fill="none" stroke-linecap="round"/>` },
    { id: "preset:n_shiba", label: "微笑柴犬", g: "other", bg: ["#059669", "#34d399"], body: `<polygon points="16,17 25,24 18,32" fill="#d97706"/><polygon points="48,17 39,24 46,32" fill="#d97706"/><circle cx="32" cy="35" r="16" fill="#f59e0b"/><path d="M19 36c3-3 7-3 13 0 6-3 10-3 13 0 0 9-6 15-13 15s-13-6-13-15z" fill="#fffbeb"/><circle cx="26" cy="32" r="2.1" fill="#1e293b"/><circle cx="38" cy="32" r="2.1" fill="#1e293b"/><circle cx="32" cy="37" r="2.2" fill="#1e293b"/><path d="M29 41c2 2 4 2 6 0" stroke="#78350f" stroke-width="1.6" fill="none" stroke-linecap="round"/>` },
    { id: "preset:n_panda", label: "软萌熊猫", g: "other", bg: ["#0d9488", "#5eead4"], body: `<circle cx="19" cy="20" r="6" fill="#1e293b"/><circle cx="45" cy="20" r="6" fill="#1e293b"/><circle cx="32" cy="35" r="16" fill="#f8fafc"/><ellipse cx="25" cy="32" rx="4.5" ry="5.5" transform="rotate(-18 25 32)" fill="#1e293b"/><ellipse cx="39" cy="32" rx="4.5" ry="5.5" transform="rotate(18 39 32)" fill="#1e293b"/><circle cx="26" cy="32" r="1.6" fill="#fff"/><circle cx="38" cy="32" r="1.6" fill="#fff"/><ellipse cx="32" cy="38" rx="2.8" ry="2" fill="#1e293b"/><path d="M28 42c2 2 6 2 8 0" stroke="#1e293b" stroke-width="1.6" fill="none" stroke-linecap="round"/>` },
    { id: "preset:n_star", label: "极光星月", g: "other", bg: ["#4f46e5", "#06b6d4"], body: `<circle cx="32" cy="32" r="20" fill="rgba(255,255,255,0.12)"/><path d="M36 16a15 15 0 1 0 12 23A12 12 0 1 1 36 16z" fill="#fde047"/><polygon points="43,18 44.5,22 48.5,23.5 44.5,25 43,29 41.5,25 37.5,23.5 41.5,22" fill="#fef9c3"/><circle cx="22" cy="24" r="1.8" fill="#e0f2fe"/>` },
  ];
  function defaultAvatarForGender(g) { return g === "male" ? "preset:m_gentleman" : g === "female" ? "preset:f_elegant" : "preset:n_star"; }
  function renderPresetSvg(preset) {
    const uid = `g_${preset.id.replace(/[^a-z0-9]/gi, "_")}_${Math.random().toString(36).slice(2, 6)}`;
    return `<svg viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="${uid}" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="${preset.bg[0]}"/><stop offset="100%" stop-color="${preset.bg[1]}"/></linearGradient></defs><rect width="64" height="64" fill="url(#${uid})"/>${preset.body}</svg>`;
  }
  function renderAvatarHtml(avatar, name = "", gender = "unspecified", sizeCls = "avatar-sm") {
    const ring = gender === "male" ? "avatar-ring-male" : gender === "female" ? "avatar-ring-female" : "avatar-ring-other";
    const val = (avatar || "").trim() || defaultAvatarForGender(gender);
    if (val.startsWith("data:image/")) return `<span class="avatar ${sizeCls} ${ring}" title="${esc(name)}"><img src="${esc(val)}" alt="${esc(name)}" /></span>`;
    const preset = AVATAR_PRESETS.find((p) => p.id === val) || AVATAR_PRESETS.find((p) => p.id === defaultAvatarForGender(gender)) || AVATAR_PRESETS[0];
    return `<span class="avatar ${sizeCls} ${ring}" title="${esc(name || preset.label)}">${renderPresetSvg(preset)}</span>`;
  }
  function renderGenderBadge(gender) { const [t, c] = GENDER_META[gender] || GENDER_META.unspecified; return `<span class="gender-pill ${c}">${esc(t)}</span>`; }
  function memberByIdOrName(uid, name) {
    const list = state.familyMembers || [];
    if (uid) { const m = list.find((x) => x.id === Number(uid)); if (m) return m; }
    if (name) { const m = list.find((x) => x.display_name === name || x.username === name); if (m) return m; }
    return null;
  }
  function compressAvatarFile(file) {
    return new Promise((resolve, reject) => {
      const r = new FileReader();
      r.onerror = () => reject(new Error("读取图片失败"));
      r.onload = () => {
        const img = new Image();
        img.onerror = () => reject(new Error("不支持的图片格式"));
        img.onload = () => {
          const cv = document.createElement("canvas"); cv.width = 160; cv.height = 160;
          const side = Math.min(img.width, img.height);
          cv.getContext("2d").drawImage(img, Math.floor((img.width - side) / 2), Math.floor((img.height - side) / 2), side, side, 0, 0, 160, 160);
          resolve(cv.toDataURL("image/jpeg", 0.84));
        };
        img.src = r.result;
      };
      r.readAsDataURL(file);
    });
  }
  function mountAvatarPicker(el, initVal, initGender, gSel) {
    if (!el) return null;
    let current = (initVal || "").trim() || defaultAvatarForGender(initGender || "unspecified"), customPicked = Boolean(initVal);
    const draw = () => {
      const g = gSel ? gSel.value : initGender || "unspecified";
      el.innerHTML = `<div class="avatar-upload-bar"><div>${renderAvatarHtml(current, "当前头像", g, "avatar-lg")}</div><div style="display:flex;flex-direction:column;gap:4px;"><label class="btn btn-secondary btn-sm file-btn">上传本地照片<input type="file" accept="image/jpeg,image/png,image/webp" class="js-av-file" hidden /></label><span class="muted" style="font-size:11px;">支持点选精美头像或上传照片</span></div></div><div class="avatar-picker-grid">${AVATAR_PRESETS.map((p) => `<button type="button" class="avatar-choice ${current === p.id ? "active" : ""}" data-preset="${p.id}" title="${esc(p.label)}">${renderAvatarHtml(p.id, p.label, p.g, "avatar-md")}</button>`).join("")}</div>`;
      el.querySelectorAll(".avatar-choice").forEach((b) => { b.onclick = () => { current = b.dataset.preset; customPicked = true; draw(); }; });
      const fi = el.querySelector(".js-av-file");
      if (fi) fi.onchange = async (ev) => { const f = ev.target.files?.[0]; if (!f) return; try { current = await compressAvatarFile(f); customPicked = true; draw(); } catch (e) { showToast(e.message, true); } };
    };
    if (gSel) gSel.addEventListener("change", () => { if (!customPicked && !current.startsWith("data:image/")) current = defaultAvatarForGender(gSel.value); draw(); });
    draw();
    return { getValue: () => current };
  }
  let setupAvatarPicker = null, joinAvatarPicker = null;

  const $ = (id) => document.getElementById(id);
  const esc = (s) =>
    String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  const fmtCents = (c) => (Number(c || 0) / 100).toLocaleString("zh-CN", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const fmtMoney = (v) => Number(v || 0).toLocaleString("zh-CN", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const todayStr = () => new Date().toISOString().slice(0, 10);
  const monthStr = () => new Date().toISOString().slice(0, 7);

  const ACCOUNT_TYPE_LABEL = {
    bank: "储蓄卡", cash: "现金/货币", brokerage: "证券账户", alipay: "支付宝", wechat: "微信钱包", credit: "信用卡(负债)", loan: "贷款(负债)",
  };
  const CLASS_LABEL = { equity: "权益股票", fund: "基金ETF", bond: "固收债券", cash: "现金备用", other: "另类/黄金" };
  const SIDE_LABEL = { side_a: "甲方", side_b: "乙方", member: "家庭成员" };
  const ARG_TYPE_LABEL = {
    bottom_line: "事前底线/契约",
    evidence: "客观凭证/记录",
    fact: "具体事实",
    cost_impact: "财务/机会成本",
    principle: "家庭原则主张",
    emotion_need: "情绪/感受诉求",
  };
  const REFL_TYPE_LABEL = {
    progress: "事后进展",
    execution_check: "执行验收",
    reflection: "复盘反思",
    apology: "沟通修复",
    agreement_update: "规则修订",
  };

  async function pbkdf2Hash(password, saltHex) {
    const enc = new TextEncoder();
    const keyMat = await crypto.subtle.importKey("raw", enc.encode(password), "PBKDF2", false, ["deriveBits"]);
    const saltBytes = new Uint8Array(saltHex.match(/.{2}/g).map((b) => parseInt(b, 16)));
    const bits = await crypto.subtle.deriveBits(
      { name: "PBKDF2", salt: saltBytes, iterations: 100000, hash: "SHA-256" },
      keyMat,
      256
    );
    return Array.from(new Uint8Array(bits)).map((b) => b.toString(16).padStart(2, "0")).join("");
  }

  function randomHex(len = 16) {
    const arr = new Uint8Array(len);
    crypto.getRandomValues(arr);
    return Array.from(arr).map((b) => b.toString(16).padStart(2, "0")).join("");
  }

  function genInviteCode() {
    return "HOME-" + randomHex(3).toUpperCase();
  }

  async function sha256Hex(str) {
    const bits = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(str));
    return Array.from(new Uint8Array(bits)).map((b) => b.toString(16).padStart(2, "0")).join("");
  }

  function defaultVault() {
    return {
      family: { id: 1, name: "家庭财富与决策中心", invite_code: genInviteCode() },
      users: [],
      logs: [`${new Date().toISOString()} | HomeOS Pages local vault ready`],
      settings: {
        family_name: "家庭财富与决策中心",
        base_currency: "CNY",
        fx_usd_cny: "7.20",
        fx_hkd_cny: "0.92",
        ai_base_url: "",
        ai_api_key: "",
        ai_model: "gpt-4o-mini",
      },
      nextId: 100,
      accounts: [],
      transactions: [],
      budgets: [],
      holdings: [],
      investment_trades: [],
      allocation_targets: [
        { asset_class: "equity", target_pct: 45, tolerance_pct: 5, note: "股票/指数权益类" },
        { asset_class: "fund", target_pct: 20, tolerance_pct: 5, note: "主动/ETF基金配置" },
        { asset_class: "bond", target_pct: 15, tolerance_pct: 5, note: "国债/固收稳健资产" },
        { asset_class: "cash", target_pct: 15, tolerance_pct: 5, note: "货币基金与活期备用金" },
        { asset_class: "other", target_pct: 5, tolerance_pct: 3, note: "黄金/REITs/另类资产" },
      ],
      decisions: [],
      resources: [],
      disputes: [],
      dispute_arguments: [],
      dispute_rulings: [],
      dispute_reflections: [],
      projects: [],
      project_updates: [],
      project_reviews: [],
      llm_profiles: [],
      immutable_history: [],
    };
  }

  async function appendLocalHistory(v, entityType, entityId, parentType, parentId, action, me, summary, beforeVal, afterVal) {
    v.immutable_history = v.immutable_history || [];
    const prevHash = v.immutable_history.length ? v.immutable_history[v.immutable_history.length - 1].entry_hash : "GENESIS";
    const id = ++v.nextId;
    const createdAt = new Date().toISOString();
    const beforeJson = beforeVal == null ? null : typeof beforeVal === "string" ? beforeVal : JSON.stringify(beforeVal);
    const afterJson = afterVal == null ? null : typeof afterVal === "string" ? afterVal : JSON.stringify(afterVal);
    const payload = `${prevHash}|${entityType}|${entityId}|${parentType || ""}|${parentId ?? ""}|${action}|${me?.id || 0}|${summary}|${beforeJson || ""}|${afterJson || ""}|${createdAt}`;
    const entryHash = await sha256Hex(payload);
    v.immutable_history.push({
      id,
      entity_type: entityType,
      entity_id: entityId,
      parent_entity_type: parentType || null,
      parent_entity_id: parentId ?? null,
      action,
      actor_user_id: me?.id || null,
      actor_name: me?.display_name || "系统",
      actor_side: me?.party_side || "system",
      summary,
      before_json: beforeJson,
      after_json: afterJson,
      prev_hash: prevHash,
      entry_hash: entryHash,
      created_at: createdAt,
    });
  }

  function loadVault() {
    try {
      const raw = localStorage.getItem(STORE_KEY);
      return raw ? JSON.parse(raw) : defaultVault();
    } catch {
      return defaultVault();
    }
  }

  function saveVault(v) {
    localStorage.setItem(STORE_KEY, JSON.stringify(v));
  }

  function logLocal(v, msg) {
    v.logs = [...(v.logs || []).slice(-199), `${new Date().toISOString()} | ${msg}`];
  }

  function currentVaultUser(v) {
    const uname = sessionStorage.getItem("homeos_pages_user");
    if (!uname) return null;
    return (v.users || []).find((u) => u.username === uname) || null;
  }

  function fxMult(cur, settings) {
    const c = (cur || "CNY").toUpperCase();
    if (c === "USD") return Number(settings.fx_usd_cny || 7.2);
    if (c === "HKD") return Number(settings.fx_hkd_cny || 0.92);
    return 1;
  }

  function applyLocalTxDelta(v, accId, toId, txType, amt, sign) {
    const src = v.accounts.find((a) => a.id === accId);
    if (!src) throw new Error("账户不存在");
    if (txType === "income") {
      src.balance_cents += (src.is_liability ? -amt : amt) * sign;
    } else if (txType === "expense") {
      src.balance_cents += (src.is_liability ? amt : -amt) * sign;
    } else if (txType === "transfer") {
      const dst = v.accounts.find((a) => a.id === toId);
      if (!dst || dst.id === src.id) throw new Error("转入账户无效");
      src.balance_cents += (src.is_liability ? amt : -amt) * sign;
      dst.balance_cents += (dst.is_liability ? -amt : amt) * sign;
    }
  }

  function daysUntil(dateStr) {
    if (!dateStr) return null;
    const t = new Date(`${dateStr}T00:00:00Z`).getTime();
    if (Number.isNaN(t)) return null;
    const now = new Date();
    const todayUtc = Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate());
    return Math.round((t - todayUtc) / 86400000);
  }

  function runLocalBoundaryEngine(dispute, args) {
    const sideAFacts = [], sideBFacts = [], emotional = [], pointRulings = [];
    let scoreA = 0, scoreB = 0, aObj = 0, bObj = 0, aEmo = 0, bEmo = 0;
    const rulesLower = (dispute.boundary_rules || "").toLowerCase();

    for (const a of args) {
      const isA = a.party_side === "side_a";
      const sLabel = isA ? dispute.side_a_label : dispute.side_b_label;
      const w = Math.max(1, Math.min(5, Number(a.weight_claim || 3)));
      const mult = { bottom_line: 2.2, evidence: 2.0, fact: 1.8, cost_impact: 1.7, principle: 1.3, emotion_need: 0.5 }[a.arg_type] || 1.0;
      const mentions = rulesLower.length > 0 && rulesLower.split(/[\s,，。；;：:]+/).filter((t) => t.length >= 2).some((t) => `${a.title} ${a.content}`.toLowerCase().includes(t));

      let verdict = "partial", reason = "原则立场具参考性，但缺客观证据。", pts = w * 1.1;
      if (a.arg_type === "emotion_need") {
        isA ? aEmo++ : bEmo++;
        emotional.push(`[${sLabel}] ${a.title}：${a.content}`);
        verdict = "rejected";
        reason = "属于个人情绪或主观感受表达，值得沟通安抚但不构成边界裁判依据。";
        pts = 0.5 * w;
      } else if ((a.content || "").length < 10) {
        emotional.push(`[${sLabel}] ${a.title}（陈述过短待举证）`);
        verdict = "rejected";
        reason = "陈述过短缺少具体时间或事实依据，不予采信。";
        pts = 0.4 * w;
      } else if (["bottom_line", "evidence", "fact", "cost_impact"].includes(a.arg_type) || mentions) {
        isA ? aObj++ : bObj++;
        (isA ? sideAFacts : sideBFacts).push(`${a.title}：${a.content}`);
        verdict = "accepted";
        reason = mentions ? "命中预设家庭边界规则且有客观支撑，予以采信。" : "提供了客观事实、成本或底线依据，予以采信。";
        pts = w * mult * (mentions ? 1.35 : 1.0);
      } else {
        (isA ? sideAFacts : sideBFacts).push(`${a.title}（原则主张）`);
      }
      isA ? (scoreA += pts) : (scoreB += pts);
      pointRulings.push({ argument_id: a.id, party_side: a.party_side, title: a.title, verdict, reason });
    }

    const total = scoreA + scoreB;
    let ratioA = total > 0.01 ? Math.round((scoreA / total) * 100) : 56;
    ratioA = Math.max(10, Math.min(90, ratioA));
    let ratioB = 100 - ratioA;
    if (Math.abs(ratioA - ratioB) < 12) {
      if (scoreA > scoreB || (scoreA === scoreB && aObj >= bObj)) { ratioA = 56; ratioB = 44; }
      else { ratioA = 44; ratioB = 56; }
    }
    const primary = ratioA > ratioB ? "side_a" : "side_b";
    const winner = primary === "side_a" ? dispute.side_a_label : dispute.side_b_label;
    const loser = primary === "side_a" ? dispute.side_b_label : dispute.side_a_label;
    const reviewDate = new Date(Date.now() + 14 * 86400000).toISOString().slice(0, 10);

    return {
      engine: "rules",
      model_name: "homeos-boundary-engine-v1",
      step1_facts_emotions: {
        side_a_facts: sideAFacts,
        side_b_facts: sideBFacts,
        emotional_or_unverified: emotional,
        core_conflict: `围绕「${dispute.title}」（${dispute.category}）的边界规则与事实举证分歧。`,
      },
      step2_boundary_checks: [
        { dimension: "1. 事实与情绪剥离边界", status: aEmo > aObj || bEmo > bObj ? "tense" : "compliant", side_affected: aEmo > bEmo ? dispute.side_a_label : bEmo > aEmo ? dispute.side_b_label : "双方", detail: `${dispute.side_a_label} 客观证据 ${aObj} 条(情绪 ${aEmo})；${dispute.side_b_label} 客观证据 ${bObj} 条(情绪 ${bEmo})。` },
        { dimension: "2. 事前家庭边界契约", status: dispute.boundary_rules ? "compliant" : "tense", side_affected: "双方共同规则", detail: dispute.boundary_rules ? `对照设定边界「${dispute.boundary_rules}」核验。` : "未预设书面规则，按客观成本与举证力裁定。" },
        { dimension: "3. 权责对等与可执行性", status: Math.abs(scoreA - scoreB) > 3 ? "breached" : "tense", side_affected: loser, detail: "单方不得凭情绪诉求将无限成本转嫁给另一方。" },
      ],
      step3_point_rulings: pointRulings,
      primary_supported_side: primary,
      ratio_side_a: ratioA,
      ratio_side_b: ratioB,
      decisive_verdict: `经五步边界核验，明确支持【${winner}】核心主张（${ratioA}% : ${ratioB}%）。${loser}须优先调整争议行为，拒绝各打五十大板。`,
      anti_fence_sitting_note: `拒绝 50/50 和稀泥：${dispute.side_a_label} 证据分 ${scoreA.toFixed(1)} vs ${dispute.side_b_label} ${scoreB.toFixed(1)}，按边界优先原则决出主次。`,
      action_items: {
        side_a_actions: [primary === "side_a" ? "坚持边界同时安抚对方情绪并记录执行。" : "按裁决调整诉求，补充新证据可申请复裁。"],
        side_b_actions: [primary === "side_b" ? "按主支持方案落地并在14天内记录进展。" : "正视被驳回论点，7日内给出具体改进措施。"],
        shared_rule_update: `建议将「${dispute.title}」的裁决尺度写入长期家庭规则。`,
      },
      review_date: reviewDate,
    };
  }

  function maskKey(k) {
    const s = (k || "").trim();
    if (!s) return "";
    if (s.length <= 8) return "****";
    return `${s.slice(0, 4)}****${s.slice(-4)}`;
  }

  function resolveLocalLlmConfig(v, reqProfileId) {
    const list = v.llm_profiles || [];
    if (reqProfileId) {
      const hit = list.find((p) => p.id === Number(reqProfileId));
      if (!hit) throw new Error("指定的大模型配置不存在");
      return { profile_name: hit.name, provider: hit.provider || "openai_compatible", base_url: hit.base_url, api_key: hit.api_key || "", model_name: hit.model_name, temperature: Number(hit.temperature ?? 0.2) };
    }
    const def = list.find((p) => p.is_default) || list[0];
    if (def) return { profile_name: def.name, provider: def.provider || "openai_compatible", base_url: def.base_url, api_key: def.api_key || "", model_name: def.model_name, temperature: Number(def.temperature ?? 0.2) };
    if ((v.settings.ai_base_url || "").trim() && (v.settings.ai_api_key || "").trim()) {
      return { profile_name: "系统设置AI", provider: "openai_compatible", base_url: v.settings.ai_base_url, api_key: v.settings.ai_api_key, model_name: v.settings.ai_model || "gpt-4o-mini", temperature: 0.2 };
    }
    return null;
  }

  async function callLocalLlmChat(cfg, sys, usr, maxTokens = 2048) {
    const base = (cfg.base_url || "").trim().replace(/\/+$/, "");
    const key = (cfg.api_key || "").trim();
    const model = (cfg.model_name || "gpt-4o-mini").trim();
    const temp = Number(cfg.temperature ?? 0.2);
    if (!base || !key) throw new Error(`大模型「${cfg.profile_name}」未配置 Base URL 与 API Key`);
    if (cfg.provider === "anthropic") {
      const endpoint = base.endsWith("/messages") ? base : base.endsWith("/v1") ? `${base}/messages` : `${base}/v1/messages`;
      const resp = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json", "x-api-key": key, "anthropic-version": "2023-06-01" },
        body: JSON.stringify({ model, max_tokens: maxTokens, temperature: temp, system: sys, messages: [{ role: "user", content: usr }] }),
      });
      const json = await resp.json();
      if (!resp.ok) throw new Error(json.error?.message || `Anthropic HTTP ${resp.status}`);
      return json.content?.[0]?.text || "";
    }
    if (cfg.provider === "gemini") {
      const endpoint = base.includes(":generateContent") ? `${base}?key=${key}` : `${base}/models/${model}:generateContent?key=${key}`;
      const resp = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ systemInstruction: { parts: [{ text: sys }] }, contents: [{ role: "user", parts: [{ text: usr }] }], generationConfig: { temperature: temp, maxOutputTokens: maxTokens } }),
      });
      const json = await resp.json();
      if (!resp.ok) throw new Error(json.error?.message || `Gemini HTTP ${resp.status}`);
      return json.candidates?.[0]?.content?.parts?.[0]?.text || "";
    }
    const endpoint = base.endsWith("/chat/completions") ? base : `${base}/chat/completions`;
    const resp = await fetch(endpoint, {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: `Bearer ${key}` },
      body: JSON.stringify({ model, temperature: temp, max_tokens: maxTokens, messages: [{ role: "system", content: sys }, { role: "user", content: usr }] }),
    });
    const json = await resp.json();
    if (!resp.ok) throw new Error(json.error?.message || `HTTP ${resp.status}`);
    return json.choices?.[0]?.message?.content || "";
  }

  async function callLocalLlm(v, dispute, args, refs, reqProfileId = null) {
    const cfg = resolveLocalLlmConfig(v, reqProfileId);
    if (!cfg) throw new Error("尚未配置可用的大模型");
    const sys = `你是 HomeOS 家庭理性边界裁判 AI。分五步判断边界，严禁和稀泥、禁止 50/50。必须输出纯 JSON：ratio_side_a + ratio_side_b == 100 且 |ratio_side_a - ratio_side_b| >= 10，并覆盖每条 argument_id。`;
    const usr = JSON.stringify({ dispute, arguments: args, reflections: refs });
    const content = await callLocalLlmChat(cfg, sys, usr, 2400);
    const match = content.match(/\{[\s\S]*\}/);
    if (!match) throw new Error("AI 响应未包含 JSON");
    const parsed = JSON.parse(match[0]);
    let ra = Math.max(5, Math.min(95, Number(parsed.ratio_side_a || 56)));
    let rb = 100 - ra;
    if (Math.abs(ra - rb) < 10) { ra = parsed.primary_supported_side === "side_b" ? 44 : 56; rb = 100 - ra; }
    parsed.ratio_side_a = ra;
    parsed.ratio_side_b = rb;
    parsed.engine = "llm";
    parsed.model_name = `${cfg.model_name} (${cfg.profile_name})`;
    return parsed;
  }

  async function localApi(path, options = {}) {
    const method = (options.method || "GET").toUpperCase();
    const body = options.body ? JSON.parse(options.body) : null;
    const v = loadVault();
    const [cleanPath, qs] = path.split("?");
    const params = new URLSearchParams(qs || "");

    if (cleanPath === "/healthz") return { ok: true, service: "homeOs-pages", version: VERSION };
    if (cleanPath === "/api/version") return { ok: true, service: "homeOs-pages", version: VERSION, mode: "browser-vault" };

    if (cleanPath === "/api/auth/status") {
      const cur = currentVaultUser(v);
      return {
        ok: true,
        initialized: (v.users || []).length > 0,
        authenticated: Boolean(cur),
        user_id: cur?.id || null,
        username: cur?.username || null,
        display_name: cur?.display_name || null,
        gender: cur?.gender || "unspecified",
        avatar: cur?.avatar || defaultAvatarForGender(cur?.gender || "unspecified"),
        party_side: cur?.party_side || null,
        is_admin: Boolean(cur?.is_admin),
        family_name: v.family?.name || v.settings.family_name,
        version: VERSION,
      };
    }

    if (cleanPath === "/api/auth/setup" && method === "POST") {
      if ((v.users || []).length > 0) throw new Error("家庭已初始化，请登录或凭邀请码加入");
      const salt = randomHex(16);
      const hash = await pbkdf2Hash(body.password, salt);
      const gender = body.gender || "unspecified";
      const avatar = (body.avatar || "").trim() || defaultAvatarForGender(gender);
      const u = {
        id: 1,
        username: body.username.trim(),
        display_name: (body.display_name || body.username).trim(),
        gender,
        avatar,
        party_side: "side_a",
        is_admin: true,
        salt,
        hash,
      };
      v.family = { id: 1, name: (body.family_name || "家庭财富与决策中心").trim(), invite_code: genInviteCode() };
      v.settings.family_name = v.family.name;
      v.users = [u];
      logLocal(v, `family initialized by '${u.username}'`);
      saveVault(v);
      sessionStorage.setItem("homeos_pages_user", u.username);
      return { ok: true, user_id: u.id, ...u, family_name: v.family.name, invite_code: v.family.invite_code, token: "local" };
    }

    if (cleanPath === "/api/auth/join" && method === "POST") {
      if (body.invite_code.trim().toUpperCase() !== v.family?.invite_code) throw new Error("家庭邀请码无效");
      if (v.users.some((u) => u.username === body.username.trim())) throw new Error("账号名已存在");
      const salt = randomHex(16);
      const hash = await pbkdf2Hash(body.password, salt);
      const gender = body.gender || "unspecified";
      const avatar = (body.avatar || "").trim() || defaultAvatarForGender(gender);
      const u = {
        id: ++v.nextId,
        username: body.username.trim(),
        display_name: (body.display_name || body.username).trim(),
        gender,
        avatar,
        party_side: body.party_side || "side_b",
        is_admin: false,
        salt,
        hash,
      };
      v.users.push(u);
      saveVault(v);
      sessionStorage.setItem("homeos_pages_user", u.username);
      return { ok: true, user_id: u.id, ...u, family_name: v.family.name, token: "local" };
    }

    if (cleanPath === "/api/auth/login" && method === "POST") {
      const u = (v.users || []).find((x) => x.username === body.username.trim());
      if (!u) throw new Error("用户名或密码错误");
      const check = await pbkdf2Hash(body.password, u.salt);
      if (check !== u.hash) throw new Error("用户名或密码错误");
      sessionStorage.setItem("homeos_pages_user", u.username);
      logLocal(v, `user '${u.username}' unlocked vault`);
      saveVault(v);
      return { ok: true, user_id: u.id, ...u, gender: u.gender || "unspecified", avatar: u.avatar || defaultAvatarForGender(u.gender || "unspecified"), family_name: v.family.name, token: "local" };
    }

    if (cleanPath === "/api/auth/logout" && method === "POST") {
      sessionStorage.removeItem("homeos_pages_user");
      return { ok: true };
    }

    const me = currentVaultUser(v);
    if (!me) throw new Error("请先登录解锁");

    if (cleanPath === "/api/auth/change-password" && method === "POST") {
      if (await pbkdf2Hash(body.old_password, me.salt) !== me.hash) throw new Error("原密码错误");
      const ns = randomHex(16);
      me.salt = ns;
      me.hash = await pbkdf2Hash(body.new_password, ns);
      saveVault(v);
      return { ok: true };
    }

    if (cleanPath === "/api/auth/profile" && method === "PUT") {
      const before = { display_name: me.display_name, gender: me.gender || "unspecified", avatar: (me.avatar || "").startsWith("data:image/") ? "[custom_photo]" : me.avatar || "" };
      if (body.display_name?.trim()) me.display_name = body.display_name.trim();
      if (body.gender) me.gender = body.gender;
      if (body.avatar) me.avatar = body.avatar;
      if (body.party_side) me.party_side = body.party_side;
      const after = { display_name: me.display_name, gender: me.gender, avatar: (me.avatar || "").startsWith("data:image/") ? "[custom_photo]" : me.avatar };
      await appendLocalHistory(v, "user_profile", me.id, null, null, "update_profile", me, `更新成员「${me.display_name}」性别与头像资料`, before, after);
      saveVault(v);
      return { ok: true, user: { id: me.id, username: me.username, display_name: me.display_name, gender: me.gender, avatar: me.avatar, party_side: me.party_side, is_admin: me.is_admin } };
    }

    if (cleanPath === "/api/family/members" && method === "GET") {
      return {
        ok: true,
        family_name: v.family.name,
        invite_code: me.is_admin ? v.family.invite_code : null,
        members: v.users.map(({ id, username, display_name, gender, avatar, party_side, is_admin }) => ({ id, username, display_name, gender: gender || "unspecified", avatar: avatar || defaultAvatarForGender(gender || "unspecified"), party_side, is_admin })),
      };
    }
    if (cleanPath === "/api/family/members" && method === "POST") {
      if (!me.is_admin) throw new Error("仅管理员可直接开设成员账号");
      if (v.users.some((u) => u.username === body.username.trim())) throw new Error("账号已存在");
      const salt = randomHex(16);
      const hash = await pbkdf2Hash(body.password, salt);
      const gender = body.gender || "unspecified";
      const avatar = (body.avatar || "").trim() || defaultAvatarForGender(gender);
      const u = { id: ++v.nextId, username: body.username.trim(), display_name: (body.display_name || body.username).trim(), gender, avatar, party_side: body.party_side || "side_b", is_admin: false, salt, hash };
      v.users.push(u);
      saveVault(v);
      return { ok: true, id: u.id };
    }
    const memPutMatch = cleanPath.match(/^\/api\/family\/members\/(\d+)$/);
    if (memPutMatch && method === "PUT") {
      const mid = Number(memPutMatch[1]);
      if (mid !== me.id && !me.is_admin) throw new Error("仅管理员或本人可修改成员资料");
      const target = v.users.find((u) => u.id === mid);
      if (!target) throw new Error("成员不存在");
      const before = { display_name: target.display_name, gender: target.gender || "unspecified" };
      if (body.display_name?.trim()) target.display_name = body.display_name.trim();
      if (body.gender) target.gender = body.gender;
      if (body.avatar) target.avatar = body.avatar;
      if (body.party_side) target.party_side = body.party_side;
      await appendLocalHistory(v, "user_profile", mid, null, null, "update_profile", me, `更新成员「${target.display_name}」性别与头像资料`, before, { display_name: target.display_name, gender: target.gender });
      saveVault(v);
      return { ok: true, user: { id: target.id, username: target.username, display_name: target.display_name, gender: target.gender, avatar: target.avatar, party_side: target.party_side, is_admin: target.is_admin } };
    }
    if (cleanPath === "/api/family/invite-code/rotate" && method === "POST") {
      if (!me.is_admin) throw new Error("仅管理员可刷新邀请码");
      v.family.invite_code = genInviteCode();
      saveVault(v);
      return { ok: true, invite_code: v.family.invite_code };
    }

    if (cleanPath === "/api/overview") {
      let cashAssets = 0, liab = 0;
      for (const a of v.accounts) {
        if (a.archived) continue;
        const cny = Math.round(a.balance_cents * fxMult(a.currency, v.settings));
        if (a.is_liability) liab += cny; else cashAssets += cny;
      }
      const holdings = computeHoldings(v);
      const rebalance = computeRebalance(v, holdings);
      const invMv = holdings.reduce((s, h) => s + h.market_value_cny, 0);
      const invCost = holdings.reduce((s, h) => s + h.cost_basis_cny, 0);
      const resVal = v.resources.reduce((s, r) => s + Number(r.valuation_cents || 0), 0);
      const invCents = Math.round(invMv * 100);
      const liquidNet = cashAssets + invCents - liab;
      const ym = monthStr();
      let mInc = 0, mExp = 0;
      for (const t of v.transactions) {
        if (t.occurred_on.startsWith(ym)) {
          if (t.tx_type === "income") mInc += t.amount_cents;
          if (t.tx_type === "expense") mExp += t.amount_cents;
        }
      }
      return {
        ok: true,
        month: ym,
        kpis: {
          cash_assets_cents: cashAssets,
          invest_assets_cents: invCents,
          resource_valuation_cents: resVal,
          liabilities_cents: liab,
          liquid_net_worth_cents: liquidNet,
          total_wealth_cents: liquidNet + resVal,
          month_income_cents: mInc,
          month_expense_cents: mExp,
          month_net_cents: mInc - mExp,
          invest_pnl_cny: Number((invMv - invCost).toFixed(2)),
          open_disputes_count: (v.disputes || []).filter((d) => d.status === "open" || d.status === "ruled").length,
          active_projects_count: (v.projects || []).filter((p) => ["planning", "in_progress", "paused"].includes(p.status)).length,
          history_count: (v.immutable_history || []).length,
        },
        rebalance,
        pending_decisions: v.decisions.filter((d) => d.status === "pending").slice(0, 5),
        expiring_resources: v.resources.map((r) => ({ ...r, days_until_expiry: daysUntil(r.expires_on) })).filter((r) => r.days_until_expiry !== null && r.days_until_expiry <= 60),
      };
    }

    // Finance
    if (cleanPath === "/api/finance/accounts" && method === "GET") return { ok: true, items: v.accounts };
    if (cleanPath === "/api/finance/accounts" && method === "POST") {
      const id = ++v.nextId;
      const isLiab = body.is_liability ?? (body.account_type === "credit" || body.account_type === "loan");
      const rec = { id, ...body, is_liability: Boolean(isLiab), archived: false };
      v.accounts.push(rec);
      await appendLocalHistory(v, "account", id, null, null, "create", me, `创建账户：${body.name}`, null, rec);
      saveVault(v);
      return { ok: true, id };
    }
    if (cleanPath.startsWith("/api/finance/accounts/") && method === "PUT") {
      const id = Number(cleanPath.split("/").pop());
      const a = v.accounts.find((x) => x.id === id);
      if (!a) throw new Error("账户不存在");
      const before = { ...a };
      Object.assign(a, body);
      await appendLocalHistory(v, "account", id, null, null, "update", me, `更新账户：${a.name}`, before, a);
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath.startsWith("/api/finance/accounts/") && method === "DELETE") {
      const id = Number(cleanPath.split("/").pop());
      if (v.transactions.some((t) => t.account_id === id || t.transfer_to_account_id === id)) throw new Error("账户下有流水不可删除");
      const before = v.accounts.find((x) => x.id === id);
      v.accounts = v.accounts.filter((x) => x.id !== id);
      await appendLocalHistory(v, "account", id, null, null, "delete", me, `删除账户：${before?.name || id}`, before, null);
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/finance/transactions" && method === "GET") {
      const m = params.get("month") || "", aid = params.get("account_id") ? Number(params.get("account_id")) : null, tt = params.get("tx_type") || "", q = (params.get("q") || "").toLowerCase();
      const accName = (id) => v.accounts.find((a) => a.id === id)?.name || "";
      const items = v.transactions
        .filter((t) => (!m || t.occurred_on.startsWith(m)) && (!aid || t.account_id === aid || t.transfer_to_account_id === aid) && (!tt || t.tx_type === tt) && (!q || `${t.category} ${t.merchant} ${t.note}`.toLowerCase().includes(q)))
        .sort((a, b) => b.occurred_on.localeCompare(a.occurred_on) || b.id - a.id)
        .map((t) => ({ ...t, account_name: accName(t.account_id), transfer_to_account_name: t.transfer_to_account_id ? accName(t.transfer_to_account_id) : null }));
      return { ok: true, items };
    }
    if (cleanPath === "/api/finance/transactions" && method === "POST") {
      const id = ++v.nextId;
      applyLocalTxDelta(v, body.account_id, body.transfer_to_account_id, body.tx_type, body.amount_cents, 1);
      const rec = { id, ...body };
      v.transactions.push(rec);
      await appendLocalHistory(v, "transaction", id, "account", body.account_id, "create", me, `记账(${body.tx_type})：${body.category}`, null, rec);
      saveVault(v);
      return { ok: true, id };
    }
    if (cleanPath.startsWith("/api/finance/transactions/") && method === "DELETE") {
      const id = Number(cleanPath.split("/").pop());
      const idx = v.transactions.findIndex((t) => t.id === id);
      if (idx === -1) throw new Error("流水不存在");
      const t = v.transactions[idx];
      applyLocalTxDelta(v, t.account_id, t.transfer_to_account_id, t.tx_type, t.amount_cents, -1);
      v.transactions.splice(idx, 1);
      await appendLocalHistory(v, "transaction", id, "account", t.account_id, "delete", me, `冲销删除流水：${t.category}`, t, null);
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/finance/budgets" && method === "GET") {
      const m = params.get("month") || monthStr();
      return {
        ok: true,
        month: m,
        items: v.budgets.filter((b) => b.month === m).map((b) => {
          const spent = v.transactions.filter((t) => t.tx_type === "expense" && t.occurred_on.startsWith(m) && t.category === b.category).reduce((s, t) => s + t.amount_cents, 0);
          return { ...b, spent_cents: spent, remaining_cents: b.limit_cents - spent, usage_pct: b.limit_cents > 0 ? Number(((spent / b.limit_cents) * 100).toFixed(1)) : 0, over_budget: spent > b.limit_cents };
        }),
      };
    }
    if (cleanPath === "/api/finance/budgets" && method === "POST") {
      const ex = v.budgets.find((b) => b.month === body.month && b.category === body.category);
      if (ex) Object.assign(ex, body); else v.budgets.push({ id: ++v.nextId, ...body });
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath.startsWith("/api/finance/budgets/") && method === "DELETE") {
      v.budgets = v.budgets.filter((b) => b.id !== Number(cleanPath.split("/").pop()));
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/finance/cashflow") {
      const map = new Map();
      for (const t of v.transactions) {
        if (t.tx_type !== "income" && t.tx_type !== "expense") continue;
        const ym = t.occurred_on.slice(0, 7);
        const cur = map.get(ym) || { income: 0, expense: 0 };
        t.tx_type === "income" ? (cur.income += t.amount_cents) : (cur.expense += t.amount_cents);
        map.set(ym, cur);
      }
      const series = Array.from(map.entries()).sort((a, b) => a[0].localeCompare(b[0])).map(([month, val]) => ({
        month, income_cents: val.income, expense_cents: val.expense, net_cents: val.income - val.expense,
        savings_rate_pct: val.income > 0 ? Number((((val.income - val.expense) / val.income) * 100).toFixed(1)) : 0,
      }));
      const activeMonth = series.length ? series[series.length - 1].month : monthStr();
      const catMap = new Map(); let totalExp = 0;
      for (const t of v.transactions) {
        if (t.tx_type === "expense" && t.occurred_on.startsWith(activeMonth)) {
          catMap.set(t.category, (catMap.get(t.category) || 0) + t.amount_cents);
          totalExp += t.amount_cents;
        }
      }
      const expense_categories = Array.from(catMap.entries()).sort((a, b) => b[1] - a[1]).map(([category, amount_cents]) => ({
        category, amount_cents, share_pct: totalExp > 0 ? Number(((amount_cents / totalExp) * 100).toFixed(1)) : 0,
      }));
      return { ok: true, series, active_month: activeMonth, expense_categories };
    }

    // Invest
    if (cleanPath === "/api/invest/holdings" && method === "GET") return { ok: true, items: computeHoldings(v) };
    if (cleanPath === "/api/invest/holdings" && method === "POST") { const id = ++v.nextId; const rec = { id, ...body }; v.holdings.push(rec); await appendLocalHistory(v, "holding", id, null, null, "create", me, `新增持仓：${body.name}(${body.symbol})`, null, rec); saveVault(v); return { ok: true, id }; }
    if (cleanPath.startsWith("/api/invest/holdings/") && method === "PUT") { const id = Number(cleanPath.split("/").pop()); const h = v.holdings.find((x) => x.id === id); if (!h) throw new Error("持仓不存在"); const before = { ...h }; Object.assign(h, body); await appendLocalHistory(v, "holding", id, null, null, "update", me, `更新持仓：${h.name}`, before, h); saveVault(v); return { ok: true }; }
    if (cleanPath.startsWith("/api/invest/holdings/") && method === "DELETE") { const id = Number(cleanPath.split("/").pop()); const before = v.holdings.find((x) => x.id === id); v.holdings = v.holdings.filter((x) => x.id !== id); v.investment_trades = v.investment_trades.filter((t) => t.holding_id !== id); await appendLocalHistory(v, "holding", id, null, null, "delete", me, `删除持仓：${before?.name || id}`, before, null); saveVault(v); return { ok: true }; }
    if (cleanPath === "/api/invest/trades" && method === "GET") return { ok: true, items: v.investment_trades.map((t) => ({ ...t, symbol: v.holdings.find((x) => x.id === t.holding_id)?.symbol || "", holding_name: v.holdings.find((x) => x.id === t.holding_id)?.name || "" })) };
    if (cleanPath === "/api/invest/trades" && method === "POST") {
      const h = v.holdings.find((x) => x.id === body.holding_id);
      if (!h) throw new Error("持仓不存在");
      let total = 0;
      if (body.side === "buy") { total = body.quantity * body.price + (body.fee || 0); const nq = h.quantity + body.quantity; h.avg_cost = nq > 0 ? (h.quantity * h.avg_cost + total) / nq : 0; h.quantity = nq; if (body.price > 0) h.current_price = body.price; }
      else if (body.side === "sell") { if (body.quantity > h.quantity + 1e-9) throw new Error("超出持仓"); h.quantity = Math.max(0, h.quantity - body.quantity); if (h.quantity <= 1e-9) { h.quantity = 0; h.avg_cost = 0; } total = Math.max(0, body.quantity * body.price - (body.fee || 0)); }
      else { total = Math.max(0, (body.quantity > 0 ? body.quantity * body.price : body.price) - (body.fee || 0)); }
      const id = ++v.nextId; const tr = { id, ...body, total_amount: Number(total.toFixed(2)) }; v.investment_trades.unshift(tr); await appendLocalHistory(v, "trade", id, "holding", h.id, "create", me, `投资交易(${body.side})：${h.name}`, null, tr); saveVault(v); return { ok: true, id };
    }
    if (cleanPath.startsWith("/api/invest/trades/") && method === "DELETE") { v.investment_trades = v.investment_trades.filter((t) => t.id !== Number(cleanPath.split("/").pop())); saveVault(v); return { ok: true }; }
    if (cleanPath === "/api/invest/targets" && method === "GET") return { ok: true, items: v.allocation_targets };
    if (cleanPath === "/api/invest/targets" && method === "PUT") {
      const sum = body.targets.reduce((s, t) => s + Number(t.target_pct || 0), 0);
      if (Math.abs(sum - 100) > 0.5) throw new Error(`比例之和须为 100%`);
      v.allocation_targets = body.targets; saveVault(v); return { ok: true };
    }
    if (cleanPath === "/api/invest/summary") {
      const holdings = computeHoldings(v), rebalance = computeRebalance(v, holdings);
      const totalMv = holdings.reduce((s, h) => s + h.market_value_cny, 0), totalCost = holdings.reduce((s, h) => s + h.cost_basis_cny, 0), pnl = totalMv - totalCost;
      const divs = v.investment_trades.filter((t) => t.side === "dividend").reduce((s, t) => s + t.total_amount, 0);
      const top5 = holdings.map((h) => h.market_value_cny).sort((a, b) => b - a).slice(0, 5).reduce((a, b) => a + b, 0);
      return { ok: true, total_market_value_cny: Number(totalMv.toFixed(2)), total_cost_cny: Number(totalCost.toFixed(2)), unrealized_pnl_cny: Number(pnl.toFixed(2)), unrealized_pnl_pct: totalCost > 0 ? Number(((pnl / totalCost) * 100).toFixed(2)) : 0, total_dividends_cny: Number(divs.toFixed(2)), holdings_count: holdings.length, top5_concentration_pct: totalMv > 0 ? Number(((top5 / totalMv) * 100).toFixed(1)) : 0, rebalance };
    }

    // Disputes, AI Ruling, Calming, Citations & Contracts
    if (cleanPath === "/api/contracts" && method === "GET") {
      const items = (v.family_contracts || []).slice().sort((a, b) => (a.status === "active" ? 0 : 1) - (b.status === "active" ? 0 : 1) || b.id - a.id);
      return { ok: true, items };
    }
    const contractArchiveMatch = cleanPath.match(/^\/api\/contracts\/(\d+)\/archive$/);
    if (contractArchiveMatch && method === "PUT") {
      const cid = Number(contractArchiveMatch[1]);
      const c = (v.family_contracts || []).find((x) => x.id === cid);
      if (!c) throw new Error("家庭契约不存在");
      c.status = "archived";
      c.updated_at = new Date().toISOString();
      await appendLocalHistory(v, "family_contract", cid, "dispute", c.source_dispute_id, "archive", me, `归档家庭契约：${c.title}`, null, c);
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/disputes/ref-candidates" && method === "GET") {
      const did = Number(params.get("dispute_id") || 0);
      const transactions = (v.transactions || []).slice(0, 20).map((t) => ({
        kind: "transaction", ref_id: t.id,
        label: `账单 #${t.id} ${t.occurred_on} ${t.category} ¥${(t.amount_cents / 100).toFixed(2)}`,
        snapshot: `${t.occurred_on} | ${t.tx_type} | ${t.category} | ¥${(t.amount_cents / 100).toFixed(2)} | ${t.merchant || ""} ${t.note || ""}`,
      }));
      const projects = (v.projects || []).slice(0, 20).map((p) => ({
        kind: "project", ref_id: p.id,
        label: `项目 #${p.id} ${p.title} (${p.progress_pct}%)`,
        snapshot: `${p.title} | 状态:${p.status} | 进度:${p.progress_pct}%`,
      }));
      const contracts = (v.family_contracts || []).filter((c) => c.status === "active").map((c) => ({
        kind: "contract", ref_id: c.id,
        label: `契约 #${c.id} ${c.title}`,
        snapshot: `若 ${c.if_trigger} → 则 ${c.then_rule}`,
      }));
      const argsList = did ? (v.dispute_arguments || []).filter((a) => a.dispute_id === did).map((a) => ({
        kind: "argument", ref_id: a.id,
        label: `论点 #${a.id} ${a.title}`,
        snapshot: `${a.author_name}: ${a.content}`,
      })) : [];
      return { ok: true, transactions, projects, contracts, arguments: argsList };
    }
    if (cleanPath === "/api/disputes" && method === "GET") {
      const items = (v.disputes || []).map((d) => {
        const args = (v.dispute_arguments || []).filter((a) => a.dispute_id === d.id);
        const rulings = (v.dispute_rulings || []).filter((r) => r.dispute_id === d.id).sort((a, b) => b.round_no - a.round_no);
        const refs = (v.dispute_reflections || []).filter((f) => f.dispute_id === d.id);
        const is_sealed = Boolean(d.side_a_closed && d.side_b_closed) || d.status === "resolved";
        const blind_unlocked = !d.blind_mode || Boolean(d.side_a_ready && d.side_b_ready);
        return {
          ...d,
          blind_mode: Boolean(d.blind_mode),
          side_a_ready: Boolean(d.side_a_ready),
          side_b_ready: Boolean(d.side_b_ready),
          blind_unlocked,
          side_a_closed: Boolean(d.side_a_closed),
          side_b_closed: Boolean(d.side_b_closed),
          is_sealed,
          side_a_count: args.filter((a) => a.party_side === "side_a").length,
          side_b_count: args.filter((a) => a.party_side === "side_b").length,
          rulings_count: rulings.length,
          reflections_count: refs.length,
          latest_ruling: rulings[0] || null,
        };
      });
      return { ok: true, items };
    }
    if (cleanPath === "/api/disputes" && method === "POST") {
      const id = ++v.nextId;
      const rec = {
        id,
        ...body,
        blind_mode: Boolean(body.blind_mode),
        side_a_ready: false,
        side_b_ready: false,
        side_a_closed: false,
        side_b_closed: false,
        closed_at: null,
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString(),
      };
      v.disputes.unshift(rec);
      await appendLocalHistory(v, "dispute", id, null, null, "create", me, `发起家庭争议：${body.title}`, null, rec);
      saveVault(v);
      return { ok: true, id };
    }
    const dispReadyMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/ready$/);
    if (dispReadyMatch && method === "POST") {
      const id = Number(dispReadyMatch[1]);
      const d = (v.disputes || []).find((x) => x.id === id);
      if (!d) throw new Error("争议不存在");
      if (me.party_side === "side_b") d.side_b_ready = true;
      else if (me.party_side === "side_a") d.side_a_ready = true;
      else {
        if (!d.side_a_ready) d.side_a_ready = true;
        else d.side_b_ready = true;
      }
      const blind_unlocked = !d.blind_mode || Boolean(d.side_a_ready && d.side_b_ready);
      await appendLocalHistory(v, "dispute", id, null, null, "ready", me, `${me.display_name} 标记双盲陈述完成亮牌`, null, { side_a_ready: d.side_a_ready, side_b_ready: d.side_b_ready });
      saveVault(v);
      return { ok: true, side_a_ready: Boolean(d.side_a_ready), side_b_ready: Boolean(d.side_b_ready), blind_unlocked };
    }
    const dispCloseMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/close$/);
    if (dispCloseMatch && method === "POST") {
      const id = Number(dispCloseMatch[1]);
      const d = (v.disputes || []).find((x) => x.id === id);
      if (!d) throw new Error("争议不存在");
      if (me.party_side === "side_b") d.side_b_closed = true;
      else if (me.party_side === "side_a") d.side_a_closed = true;
      else {
        if (!d.side_a_closed) d.side_a_closed = true;
        else d.side_b_closed = true;
      }
      const is_sealed = Boolean(d.side_a_closed && d.side_b_closed);
      if (is_sealed) {
        d.status = "resolved";
        d.closed_at = new Date().toISOString();
      }
      v.family_contracts = v.family_contracts || [];
      let contract = v.family_contracts.find((c) => c.source_dispute_id === id);
      if (!contract) {
        contract = {
          id: ++v.nextId,
          source_dispute_id: id,
          category: d.category,
          title: body.contract_title || `${d.title}约定`,
          if_trigger: body.if_trigger,
          then_rule: body.then_rule,
          agreed_by_a: Boolean(d.side_a_closed),
          agreed_by_b: Boolean(d.side_b_closed),
          status: "active",
          created_at: new Date().toISOString(),
          updated_at: new Date().toISOString(),
        };
        v.family_contracts.unshift(contract);
      } else {
        contract.title = body.contract_title || contract.title;
        contract.if_trigger = body.if_trigger;
        contract.then_rule = body.then_rule;
        contract.agreed_by_a = Boolean(d.side_a_closed);
        contract.agreed_by_b = Boolean(d.side_b_closed);
        contract.updated_at = new Date().toISOString();
      }
      await appendLocalHistory(v, "dispute", id, null, null, "close_sign", me, `${me.display_name} 签署结案翻篇契约：${contract.title}`, null, { is_sealed, contract });
      saveVault(v);
      return { ok: true, side_a_closed: Boolean(d.side_a_closed), side_b_closed: Boolean(d.side_b_closed), is_sealed, contract_id: contract.id };
    }
    const argAckMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/arguments\/(\d+)\/ack$/);
    if (argAckMatch && method === "POST") {
      const did = Number(argAckMatch[1]);
      const argId = Number(argAckMatch[2]);
      const a = (v.dispute_arguments || []).find((x) => x.id === argId && x.dispute_id === did);
      if (!a) throw new Error("论点不存在");
      if (a.author_user_id === me.id) throw new Error("只能对另一方提交的道理进行事实认可或异议");
      if (body.status === "disputed" && !(body.note || "").trim()) throw new Error("提出异议时请填写简短原因");
      a.fact_ack_status = body.status;
      a.fact_ack_note = body.note || "";
      a.fact_ack_by_user_id = me.id;
      await appendLocalHistory(v, "dispute_argument", argId, "dispute", did, "fact_ack", me, `事实核验(${body.status})：${a.title}`, null, a);
      saveVault(v);
      return { ok: true, fact_ack_status: a.fact_ack_status, fact_ack_note: a.fact_ack_note };
    }
    const dispMatch = cleanPath.match(/^\/api\/disputes\/(\d+)$/);
    if (dispMatch) {
      const id = Number(dispMatch[1]);
      const d = (v.disputes || []).find((x) => x.id === id);
      if (!d) throw new Error("争议不存在");
      if (method === "GET") {
        const blind_unlocked = !d.blind_mode || Boolean(d.side_a_ready && d.side_b_ready);
        const is_sealed = Boolean(d.side_a_closed && d.side_b_closed) || d.status === "resolved";
        const allArgs = (v.dispute_arguments || []).filter((a) => a.dispute_id === id);
        let hidden_opponent_count = 0;
        const visibleArgs = allArgs.filter((a) => {
          if (blind_unlocked || a.author_user_id === me.id) return true;
          hidden_opponent_count += 1;
          return false;
        }).map((a) => ({
          ...a,
          refs: a.refs || [],
          fact_ack_status: a.fact_ack_status || "pending",
          fact_ack_note: a.fact_ack_note || "",
          can_edit: !is_sealed && a.author_user_id === me.id,
          can_ack: !is_sealed && blind_unlocked && a.author_user_id !== me.id,
        }));
        const matching_contracts = (v.family_contracts || []).filter((c) => c.status === "active" && c.category === d.category && c.source_dispute_id !== id);
        return {
          ok: true,
          dispute: {
            ...d,
            blind_mode: Boolean(d.blind_mode),
            side_a_ready: Boolean(d.side_a_ready),
            side_b_ready: Boolean(d.side_b_ready),
            blind_unlocked,
            hidden_opponent_count,
            side_a_closed: Boolean(d.side_a_closed),
            side_b_closed: Boolean(d.side_b_closed),
            is_sealed,
          },
          arguments: visibleArgs,
          rulings: (v.dispute_rulings || []).filter((r) => r.dispute_id === id).sort((a, b) => b.round_no - a.round_no),
          reflections: (v.dispute_reflections || []).filter((f) => f.dispute_id === id).map((f) => ({ ...f, can_delete: f.author_user_id === me.id })),
          matching_contracts,
        };
      }
      if (method === "PUT") { const before = { ...d }; Object.assign(d, body, { updated_at: new Date().toISOString() }); await appendLocalHistory(v, "dispute", id, null, null, "update", me, `更新争议：${d.title}`, before, d); saveVault(v); return { ok: true }; }
      if (method === "DELETE") {
        const before = { ...d };
        v.disputes = v.disputes.filter((x) => x.id !== id);
        v.dispute_arguments = v.dispute_arguments.filter((x) => x.dispute_id !== id);
        v.dispute_rulings = v.dispute_rulings.filter((x) => x.dispute_id !== id);
        v.dispute_reflections = v.dispute_reflections.filter((x) => x.dispute_id !== id);
        await appendLocalHistory(v, "dispute", id, null, null, "delete", me, `删除争议：${before.title}`, before, null);
        saveVault(v);
        return { ok: true };
      }
    }
    const argPostMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/arguments$/);
    if (argPostMatch && method === "POST") {
      const did = Number(argPostMatch[1]);
      const d = (v.disputes || []).find((x) => x.id === did);
      if (d && (Boolean(d.side_a_closed && d.side_b_closed) || d.status === "resolved")) throw new Error("争议已签字翻篇封存，禁止继续追加旧论点");
      const side = (me.party_side === "side_a" || me.party_side === "side_b") ? me.party_side : (body.party_side || "side_a");
      const id = ++v.nextId;
      const rec = { id, dispute_id: did, author_user_id: me.id, author_name: me.display_name, party_side: side, ...body, refs: body.refs || [], fact_ack_status: "pending", fact_ack_note: "", created_at: new Date().toISOString() };
      v.dispute_arguments.push(rec);
      await appendLocalHistory(v, "dispute_argument", id, "dispute", did, "create", me, `提交道理：${body.title}`, null, rec);
      saveVault(v);
      return { ok: true, id, party_side: side };
    }
    const argItemMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/arguments\/(\d+)$/);
    if (argItemMatch) {
      const did = Number(argItemMatch[1]);
      const argId = Number(argItemMatch[2]);
      const d = (v.disputes || []).find((x) => x.id === did);
      if (d && (Boolean(d.side_a_closed && d.side_b_closed) || d.status === "resolved")) throw new Error("争议已签字翻篇封存，禁止修改或删除已封存论点");
      const a = v.dispute_arguments.find((x) => x.id === argId);
      if (!a) throw new Error("论点不存在");
      if (a.author_user_id !== me.id) throw new Error("仅允许修改或删除本人账号提交的道理");
      if (method === "PUT") { const before = { ...a }; Object.assign(a, body); await appendLocalHistory(v, "dispute_argument", argId, "dispute", did, "update", me, `修改道理：${a.title}`, before, a); saveVault(v); return { ok: true }; }
      if (method === "DELETE") { const before = { ...a }; v.dispute_arguments = v.dispute_arguments.filter((x) => x.id !== argId); await appendLocalHistory(v, "dispute_argument", argId, "dispute", did, "delete", me, `删除道理：${before.title}`, before, null); saveVault(v); return { ok: true }; }
    }
    const adjMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/adjudicate$/);
    if (adjMatch && method === "POST") {
      const did = Number(adjMatch[1]);
      const d = v.disputes.find((x) => x.id === did);
      if (!d) throw new Error("争议不存在");
      if (d.blind_mode && !(d.side_a_ready && d.side_b_ready)) throw new Error("双盲冷静期尚未结束：请双方均点击「整理完毕·亮牌」后再发起 AI 裁决");
      const args = v.dispute_arguments.filter((a) => a.dispute_id === did);
      if (!args.length) throw new Error("请至少提交一条道理后再裁决");
      const refs = v.dispute_reflections.filter((f) => f.dispute_id === did);
      const reqEng = body?.engine || "auto";
      const reqPid = body?.llm_profile_id || null;
      const cfg = reqEng === "rules" ? null : resolveLocalLlmConfig(v, reqPid);
      let out;
      if (reqEng === "llm") {
        if (!cfg) throw new Error("请先在「设置 → 多大模型配置」中添加并启用大模型");
        out = await callLocalLlm(v, d, args, refs, reqPid);
      } else if (reqEng === "auto" && cfg) {
        try { out = await callLocalLlm(v, d, args, refs, reqPid); } catch { out = runLocalBoundaryEngine(d, args); }
      } else {
        out = runLocalBoundaryEngine(d, args);
      }
      const nextRound = v.dispute_rulings.filter((r) => r.dispute_id === did).reduce((m, r) => Math.max(m, r.round_no), 0) + 1;
      const ruling = { id: ++v.nextId, dispute_id: did, round_no: nextRound, ...out, created_at: new Date().toISOString() };
      v.dispute_rulings.unshift(ruling);
      if (d.status === "open") d.status = "ruled";
      await appendLocalHistory(v, "dispute_ruling", ruling.id, "dispute", did, "adjudicate", me, `第${nextRound}轮AI裁决：${ruling.ratio_side_a}%:${ruling.ratio_side_b}%`, null, ruling);
      saveVault(v);
      return { ok: true, ruling };
    }
    const refPostMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/reflections$/);
    if (refPostMatch && method === "POST") {
      const did = Number(refPostMatch[1]);
      const id = ++v.nextId;
      const rec = { id, dispute_id: did, author_user_id: me.id, author_name: me.display_name, party_side: me.party_side, ...body, created_at: new Date().toISOString() };
      v.dispute_reflections.unshift(rec);
      await appendLocalHistory(v, "dispute_reflection", id, "dispute", did, "create", me, `补充争议反思(${body.entry_type})`, null, rec);
      saveVault(v);
      return { ok: true, id };
    }
    const refDelMatch = cleanPath.match(/^\/api\/disputes\/(\d+)\/reflections\/(\d+)$/);
    if (refDelMatch && method === "DELETE") {
      const did = Number(refDelMatch[1]);
      const refId = Number(refDelMatch[2]);
      const f = v.dispute_reflections.find((x) => x.id === refId);
      if (!f) throw new Error("记录不存在");
      if (f.author_user_id !== me.id) throw new Error("仅允许删除本人提交的进展与反思");
      v.dispute_reflections = v.dispute_reflections.filter((x) => x.id !== refId);
      await appendLocalHistory(v, "dispute_reflection", refId, "dispute", did, "delete", me, `删除争议反思 #${refId}`, f, null);
      saveVault(v);
      return { ok: true };
    }

    // Projects, Reviews & Multi-LLM & Immutable History
    if (cleanPath === "/api/projects" && method === "GET") {
      const items = (v.projects || []).map((p) => {
        const revs = (v.project_reviews || []).filter((r) => r.project_id === p.id).sort((a, b) => b.id - a.id);
        const latestR = revs[0] || null;
        return {
          ...p,
          updates_count: (v.project_updates || []).filter((u) => u.project_id === p.id).length,
          reviews_count: revs.length,
          latest_review_satisfaction: latestR?.satisfaction || null,
          latest_review_stance: latestR?.stance || null,
          latest_review_reservation_target: latestR?.reservation_target || null,
          latest_review_at: latestR?.updated_at || null,
        };
      });
      return { ok: true, items };
    }
    if (cleanPath === "/api/projects" && method === "POST") {
      v.projects = v.projects || [];
      const id = ++v.nextId;
      const now = new Date().toISOString();
      const oid = body.owner_user_id ? Number(body.owner_user_id) : null;
      const rid = body.reviewer_user_id ? Number(body.reviewer_user_id) : null;
      const ownerU = oid ? (v.users || []).find((u) => u.id === oid) : null;
      const revU = rid ? (v.users || []).find((u) => u.id === rid) : null;
      const rec = {
        id,
        title: body.title,
        category: body.category || "家庭事务",
        status: body.status || "in_progress",
        progress_pct: Math.max(0, Math.min(100, Number(body.progress_pct || 0))),
        owner_user_id: oid,
        owner_name: (body.owner_name || "").trim() || ownerU?.display_name || me.display_name,
        reviewer_user_id: rid,
        reviewer_name: (body.reviewer_name || "").trim() || revU?.display_name || "",
        target_date: body.target_date || "",
        description: body.description || "",
        created_by: me.id,
        created_at: now,
        updated_at: now,
      };
      v.projects.unshift(rec);
      await appendLocalHistory(v, "project", id, "project", id, "create", me, `创建家庭项目：${rec.title} (${rec.progress_pct}%, 负责=${rec.owner_name}, 复核=${rec.reviewer_name || "未指定"})`, null, rec);
      saveVault(v);
      return { ok: true, id };
    }
    const projItemMatch = cleanPath.match(/^\/api\/projects\/(\d+)$/);
    if (projItemMatch) {
      const pid = Number(projItemMatch[1]);
      const p = (v.projects || []).find((x) => x.id === pid);
      if (!p) throw new Error("家庭项目不存在");
      if (method === "GET") {
        const updates = (v.project_updates || [])
          .filter((u) => u.project_id === pid)
          .sort((a, b) => b.id - a.id)
          .map((u) => ({ ...u, can_edit: u.author_user_id === me.id }));
        const reviews = (v.project_reviews || [])
          .filter((r) => r.project_id === pid)
          .sort((a, b) => b.id - a.id)
          .map((r) => ({ ...r, can_edit: r.reviewer_user_id === me.id }));
        const history = (v.immutable_history || [])
          .filter((h) => (h.entity_type === "project" && h.entity_id === pid) || (h.parent_entity_type === "project" && h.parent_entity_id === pid))
          .slice()
          .reverse();
        const can_review = !p.reviewer_user_id || p.reviewer_user_id === me.id;
        return { ok: true, project: p, can_review, updates, reviews, history };
      }
      if (method === "PUT") {
        const before = { ...p };
        const oid = body.owner_user_id ? Number(body.owner_user_id) : null;
        const rid = body.reviewer_user_id ? Number(body.reviewer_user_id) : null;
        const ownerU = oid ? (v.users || []).find((u) => u.id === oid) : null;
        const revU = rid ? (v.users || []).find((u) => u.id === rid) : null;
        Object.assign(p, {
          title: body.title,
          category: body.category || p.category,
          status: body.status || p.status,
          progress_pct: Math.max(0, Math.min(100, Number(body.progress_pct ?? p.progress_pct))),
          owner_user_id: oid,
          owner_name: (body.owner_name || "").trim() || ownerU?.display_name || p.owner_name,
          reviewer_user_id: rid,
          reviewer_name: (body.reviewer_name || "").trim() || revU?.display_name || "",
          target_date: body.target_date ?? p.target_date,
          description: body.description ?? p.description,
          updated_at: new Date().toISOString(),
        });
        await appendLocalHistory(v, "project", pid, "project", pid, "update", me, `修改项目内容：${p.title} (${p.progress_pct}%)`, before, p);
        saveVault(v);
        return { ok: true };
      }
    }
    const projUpdPost = cleanPath.match(/^\/api\/projects\/(\d+)\/updates$/);
    if (projUpdPost && method === "POST") {
      const pid = Number(projUpdPost[1]);
      const p = (v.projects || []).find((x) => x.id === pid);
      if (!p) throw new Error("家庭项目不存在");
      v.project_updates = v.project_updates || [];
      const uid = ++v.nextId;
      const now = new Date().toISOString();
      const pct = Math.max(0, Math.min(100, Number(body.progress_pct_snapshot ?? p.progress_pct)));
      const upd = {
        id: uid,
        project_id: pid,
        author_user_id: me.id,
        author_name: me.display_name,
        party_side: me.party_side,
        update_type: body.update_type || "progress",
        title: body.title,
        content: body.content,
        progress_pct_snapshot: pct,
        revision_no: 1,
        created_at: now,
        updated_at: now,
      };
      v.project_updates.push(upd);
      p.progress_pct = pct;
      p.updated_at = now;
      await appendLocalHistory(v, "project_update", uid, "project", pid, "append_progress", me, `追加项目进展：${upd.title} (${pct}%)`, null, upd);
      saveVault(v);
      return { ok: true, id: uid };
    }
    const projUpdPut = cleanPath.match(/^\/api\/projects\/(\d+)\/updates\/(\d+)$/);
    if (projUpdPut && method === "PUT") {
      const pid = Number(projUpdPut[1]);
      const uid = Number(projUpdPut[2]);
      const p = (v.projects || []).find((x) => x.id === pid);
      const u = (v.project_updates || []).find((x) => x.id === uid && x.project_id === pid);
      if (!p || !u) throw new Error("进展记录不存在");
      if (u.author_user_id !== me.id) throw new Error("仅允许修改本人提交的进展内容");
      const before = { ...u };
      const pct = Math.max(0, Math.min(100, Number(body.progress_pct_snapshot ?? u.progress_pct_snapshot)));
      Object.assign(u, {
        update_type: body.update_type || u.update_type,
        title: body.title,
        content: body.content,
        progress_pct_snapshot: pct,
        revision_no: (u.revision_no || 1) + 1,
        updated_at: new Date().toISOString(),
      });
      p.progress_pct = pct;
      p.updated_at = u.updated_at;
      await appendLocalHistory(v, "project_update", uid, "project", pid, "edit_submission", me, `修改提交内容：${u.title} (v${u.revision_no})`, before, u);
      saveVault(v);
      return { ok: true, revision_no: u.revision_no };
    }
    const projRevPost = cleanPath.match(/^\/api\/projects\/(\d+)\/reviews$/);
    if (projRevPost && method === "POST") {
      const pid = Number(projRevPost[1]);
      const p = (v.projects || []).find((x) => x.id === pid);
      if (!p) throw new Error("家庭项目不存在");
      if (p.reviewer_user_id && p.reviewer_user_id !== me.id) throw new Error("仅该项目指定的复核人可提交复核意见");
      if (!(body.evidence_basis || "").trim()) throw new Error("请填写复核依据");
      if (body.stance === "reserve" && !["result_progress", "plan_approach", "both"].includes(body.reservation_target)) throw new Error("持保留意见时请明确针对效果/进度还是计划/思路");
      v.project_reviews = v.project_reviews || [];
      const rid = ++v.nextId;
      const now = new Date().toISOString();
      const rec = {
        id: rid,
        project_id: pid,
        reviewer_user_id: me.id,
        reviewer_name: me.display_name,
        reviewer_side: me.party_side,
        progress_pct_at_review: Math.max(0, Math.min(100, Number(body.progress_pct_at_review ?? p.progress_pct))),
        satisfaction: body.satisfaction,
        stance: body.stance,
        reservation_target: body.stance === "reserve" ? body.reservation_target : "",
        evidence_basis: body.evidence_basis.trim(),
        comment: (body.comment || "").trim(),
        revision_no: 1,
        created_at: now,
        updated_at: now,
      };
      v.project_reviews.push(rec);
      await appendLocalHistory(v, "project_review", rid, "project", pid, "review", me, `复核项目「${p.title}」：立场=${rec.stance}, 满意度=${rec.satisfaction}`, null, rec);
      saveVault(v);
      return { ok: true, id: rid };
    }
    const projRevPut = cleanPath.match(/^\/api\/projects\/(\d+)\/reviews\/(\d+)$/);
    if (projRevPut && method === "PUT") {
      const pid = Number(projRevPut[1]);
      const rid = Number(projRevPut[2]);
      const r = (v.project_reviews || []).find((x) => x.id === rid && x.project_id === pid);
      if (!r) throw new Error("复核记录不存在");
      if (r.reviewer_user_id !== me.id) throw new Error("仅允许修改本人提交的复核记录");
      if (!(body.evidence_basis || "").trim()) throw new Error("请填写复核依据");
      if (body.stance === "reserve" && !["result_progress", "plan_approach", "both"].includes(body.reservation_target)) throw new Error("持保留意见时请明确针对效果/进度还是计划/思路");
      const before = { ...r };
      Object.assign(r, {
        progress_pct_at_review: Math.max(0, Math.min(100, Number(body.progress_pct_at_review ?? r.progress_pct_at_review))),
        satisfaction: body.satisfaction,
        stance: body.stance,
        reservation_target: body.stance === "reserve" ? body.reservation_target : "",
        evidence_basis: body.evidence_basis.trim(),
        comment: (body.comment || "").trim(),
        revision_no: (r.revision_no || 1) + 1,
        updated_at: new Date().toISOString(),
      });
      await appendLocalHistory(v, "project_review", rid, "project", pid, "edit_review", me, `修订复核意见(v${r.revision_no})：立场=${r.stance}`, before, r);
      saveVault(v);
      return { ok: true, revision_no: r.revision_no };
    }

    // Multi-LLM Profiles
    if (cleanPath === "/api/llm/profiles" && method === "GET") {
      const items = (v.llm_profiles || []).slice().sort((a, b) => Number(b.is_default) - Number(a.is_default) || a.id - b.id).map((p) => ({
        id: p.id, name: p.name, provider: p.provider, base_url: p.base_url, api_key_configured: Boolean((p.api_key || "").trim()), api_key_hint: maskKey(p.api_key), model_name: p.model_name, temperature: Number(p.temperature ?? 0.2), is_default: Boolean(p.is_default), created_at: p.created_at, updated_at: p.updated_at,
      }));
      return { ok: true, items, active_profile_id: items.find((p) => p.is_default)?.id || null };
    }
    if (cleanPath === "/api/llm/profiles" && method === "POST") {
      v.llm_profiles = v.llm_profiles || [];
      const id = ++v.nextId;
      const now = new Date().toISOString();
      const makeDef = Boolean(body.is_default) || v.llm_profiles.length === 0;
      if (makeDef) v.llm_profiles.forEach((p) => { p.is_default = false; });
      const rec = { id, name: body.name.trim(), provider: body.provider || "openai_compatible", base_url: body.base_url.trim(), api_key: (body.api_key || "").trim(), model_name: body.model_name.trim(), temperature: Number(body.temperature ?? 0.2), is_default: makeDef, created_at: now, updated_at: now };
      v.llm_profiles.push(rec);
      const { api_key: _ak, ...safeRec } = rec;
      await appendLocalHistory(v, "llm_profile", id, null, null, "create", me, `新增大模型配置「${rec.name}」(${rec.model_name})`, null, safeRec);
      saveVault(v);
      return { ok: true, id, is_default: makeDef };
    }
    const llmActMatch = cleanPath.match(/^\/api\/llm\/profiles\/(\d+)\/activate$/);
    if (llmActMatch && method === "POST") {
      const id = Number(llmActMatch[1]);
      const hit = (v.llm_profiles || []).find((p) => p.id === id);
      if (!hit) throw new Error("模型配置不存在");
      v.llm_profiles.forEach((p) => { p.is_default = p.id === id; });
      await appendLocalHistory(v, "llm_profile", id, null, null, "switch_model", me, `切换默认大模型为「${hit.name}」(${hit.model_name})`, null, { id, model_name: hit.model_name });
      saveVault(v);
      return { ok: true, active_profile_id: id, model_name: hit.model_name };
    }
    const llmTestMatch = cleanPath.match(/^\/api\/llm\/profiles\/(\d+)\/test$/);
    if (llmTestMatch && method === "POST") {
      const id = Number(llmTestMatch[1]);
      const cfg = resolveLocalLlmConfig(v, id);
      const reply = await callLocalLlmChat(cfg, "You are a health probe.", "Reply OK", 24);
      return { ok: true, id, name: cfg.profile_name, provider: cfg.provider, model_name: cfg.model_name, reply: reply.slice(0, 80) };
    }
    const llmItemMatch = cleanPath.match(/^\/api\/llm\/profiles\/(\d+)$/);
    if (llmItemMatch) {
      const id = Number(llmItemMatch[1]);
      const p = (v.llm_profiles || []).find((x) => x.id === id);
      if (!p) throw new Error("模型配置不存在");
      if (method === "PUT") {
        const { api_key: _ob, ...before } = p;
        if (body.is_default) v.llm_profiles.forEach((x) => { x.is_default = false; });
        Object.assign(p, {
          name: body.name.trim(),
          provider: body.provider || p.provider,
          base_url: body.base_url.trim(),
          model_name: body.model_name.trim(),
          api_key: (body.api_key || "").trim() || p.api_key,
          temperature: Number(body.temperature ?? p.temperature),
          is_default: Boolean(body.is_default || p.is_default),
          updated_at: new Date().toISOString(),
        });
        const { api_key: _oa, ...after } = p;
        await appendLocalHistory(v, "llm_profile", id, null, null, "update", me, `更新大模型配置「${p.name}」`, before, after);
        saveVault(v);
        return { ok: true };
      }
      if (method === "DELETE") {
        const { api_key: _ob, ...before } = p;
        v.llm_profiles = (v.llm_profiles || []).filter((x) => x.id !== id);
        if (p.is_default && v.llm_profiles.length) v.llm_profiles[0].is_default = true;
        await appendLocalHistory(v, "llm_profile", id, null, null, "delete", me, `删除大模型配置「${p.name}」`, before, null);
        saveVault(v);
        return { ok: true };
      }
    }
    if (cleanPath === "/api/history" && method === "GET") {
      const et = params.get("entity_type") || "";
      const q = (params.get("q") || "").trim().toLowerCase();
      const items = (v.immutable_history || [])
        .filter((h) => (!et || h.entity_type === et) && (!q || `${h.summary} ${h.actor_name} ${h.before_json || ""} ${h.after_json || ""}`.toLowerCase().includes(q)))
        .slice()
        .reverse();
      return { ok: true, items };
    }
    if (cleanPath === "/api/history/verify" && method === "GET") {
      const rows = v.immutable_history || [];
      let expectedPrev = "GENESIS";
      let brokenId = null;
      for (const row of rows) {
        if (row.prev_hash !== expectedPrev) { brokenId = row.id; break; }
        const payload = `${row.prev_hash}|${row.entity_type}|${row.entity_id}|${row.parent_entity_type || ""}|${row.parent_entity_id ?? ""}|${row.action}|${row.actor_user_id || 0}|${row.summary}|${row.before_json || ""}|${row.after_json || ""}|${row.created_at}`;
        const actual = await sha256Hex(payload);
        if (actual !== row.entry_hash) { brokenId = row.id; break; }
        expectedPrev = row.entry_hash;
      }
      return { ok: true, valid: brokenId === null, total_entries: rows.length, head_hash: expectedPrev, broken_id: brokenId };
    }

    // Decisions & Resources
    if (cleanPath === "/api/decisions" && method === "GET") return { ok: true, items: v.decisions };
    if (cleanPath === "/api/decisions" && method === "POST") {
      const id = ++v.nextId;
      const ws = Number((body.score_impact * 0.5 + (11 - body.score_risk) * 0.3 + body.score_urgency * 0.2).toFixed(2));
      const rec = { id, ...body, weighted_score: ws };
      v.decisions.unshift(rec);
      await appendLocalHistory(v, "decision", id, null, null, "create", me, `新增决策：${body.title}`, null, rec);
      saveVault(v);
      return { ok: true, id, weighted_score: ws };
    }
    if (cleanPath.startsWith("/api/decisions/") && method === "PUT") {
      const id = Number(cleanPath.split("/").pop());
      const d = v.decisions.find((x) => x.id === id);
      if (!d) throw new Error("记录不存在");
      const before = { ...d };
      const ws = Number((body.score_impact * 0.5 + (11 - body.score_risk) * 0.3 + body.score_urgency * 0.2).toFixed(2));
      Object.assign(d, body, { weighted_score: ws }); await appendLocalHistory(v, "decision", id, null, null, "update", me, `更新决策：${d.title}`, before, d); saveVault(v); return { ok: true };
    }
    if (cleanPath.startsWith("/api/decisions/") && method === "DELETE") { const id = Number(cleanPath.split("/").pop()); const before = v.decisions.find((x) => x.id === id); v.decisions = v.decisions.filter((x) => x.id !== id); await appendLocalHistory(v, "decision", id, null, null, "delete", me, `删除决策：${before?.title || id}`, before, null); saveVault(v); return { ok: true }; }
    if (cleanPath === "/api/resources" && method === "GET") return { ok: true, items: v.resources.map((r) => ({ ...r, days_until_expiry: daysUntil(r.expires_on), expiring_soon: (daysUntil(r.expires_on) ?? 999) <= 60 })) };
    if (cleanPath === "/api/resources" && method === "POST") { const id = ++v.nextId; const rec = { id, ...body }; v.resources.push(rec); await appendLocalHistory(v, "resource", id, null, null, "create", me, `新增资源：${body.name}`, null, rec); saveVault(v); return { ok: true, id }; }
    if (cleanPath.startsWith("/api/resources/") && method === "PUT") { const id = Number(cleanPath.split("/").pop()); const r = v.resources.find((x) => x.id === id); if (!r) throw new Error("记录不存在"); const before = { ...r }; Object.assign(r, body); await appendLocalHistory(v, "resource", id, null, null, "update", me, `更新资源：${r.name}`, before, r); saveVault(v); return { ok: true }; }
    if (cleanPath.startsWith("/api/resources/") && method === "DELETE") { const id = Number(cleanPath.split("/").pop()); const before = v.resources.find((x) => x.id === id); v.resources = v.resources.filter((x) => x.id !== id); await appendLocalHistory(v, "resource", id, null, null, "delete", me, `删除资源：${before?.name || id}`, before, null); saveVault(v); return { ok: true }; }

    // Settings, AI test, export/import, demo, status, logs
    if (cleanPath === "/api/settings" && method === "GET") {
      const configured = Boolean((v.settings.ai_api_key || "").trim());
      return { ok: true, settings: { ...v.settings, ai_api_key: "" }, ai_api_key_configured: configured };
    }
    if (cleanPath === "/api/settings" && method === "PUT") {
      if (body.family_name) { v.settings.family_name = body.family_name; v.family.name = body.family_name; }
      if (body.fx_usd_cny) v.settings.fx_usd_cny = String(body.fx_usd_cny);
      if (body.fx_hkd_cny) v.settings.fx_hkd_cny = String(body.fx_hkd_cny);
      if (body.ai_base_url !== undefined) v.settings.ai_base_url = body.ai_base_url;
      if (body.ai_api_key) v.settings.ai_api_key = body.ai_api_key;
      if (body.ai_model) v.settings.ai_model = body.ai_model;
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/ai/test" && method === "POST") {
      const base = (v.settings.ai_base_url || "").trim().replace(/\/+$/, "");
      const key = (v.settings.ai_api_key || "").trim();
      if (!base || !key) throw new Error("请先保存 AI Base URL 和 API Key");
      const endpoint = base.endsWith("/chat/completions") ? base : `${base}/chat/completions`;
      const r = await fetch(endpoint, { method: "POST", headers: { "Content-Type": "application/json", Authorization: `Bearer ${key}` }, body: JSON.stringify({ model: v.settings.ai_model || "gpt-4o-mini", max_tokens: 16, messages: [{ role: "user", content: "ping" }] }) });
      if (!r.ok) throw new Error(`HTTP ${r.status}`);
      return { ok: true, model: v.settings.ai_model || "gpt-4o-mini" };
    }
    if (cleanPath === "/api/export") {
      const { ai_api_key: _, ...safeSettings } = v.settings;
      return {
        schema_version: 2, exported_at: new Date().toISOString(), app_version: VERSION,
        settings: safeSettings, accounts: v.accounts, transactions: v.transactions, budgets: v.budgets,
        holdings: v.holdings, investment_trades: v.investment_trades, allocation_targets: v.allocation_targets,
        decisions: v.decisions, resources: v.resources, disputes: v.disputes, dispute_arguments: v.dispute_arguments,
        dispute_rulings: v.dispute_rulings, dispute_reflections: v.dispute_reflections,
        projects: v.projects || [], project_updates: v.project_updates || [], project_reviews: v.project_reviews || [],
        llm_profiles: (v.llm_profiles || []).map(({ api_key: _ak, ...rest }) => rest), immutable_history: v.immutable_history || [],
      };
    }
    if (cleanPath === "/api/import" && method === "POST") {
      if (body.schema_version !== 1 && body.schema_version !== 2) throw new Error("不支持的备份文件版本");
      v.settings = { ...v.settings, ...(body.settings || {}) };
      v.accounts = body.accounts || []; v.transactions = body.transactions || []; v.budgets = body.budgets || [];
      v.holdings = body.holdings || []; v.investment_trades = body.investment_trades || [];
      if (body.allocation_targets?.length) v.allocation_targets = body.allocation_targets;
      v.decisions = body.decisions || []; v.resources = body.resources || [];
      v.disputes = body.disputes || []; v.dispute_arguments = body.dispute_arguments || [];
      v.dispute_rulings = body.dispute_rulings || []; v.dispute_reflections = body.dispute_reflections || [];
      v.projects = body.projects || []; v.project_updates = body.project_updates || []; v.project_reviews = body.project_reviews || [];
      await appendLocalHistory(v, "system", 0, null, null, "import_backup", me, "导入 JSON 备份文件", null, { schema_version: body.schema_version });
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/demo/load" && method === "POST") {
      if (v.accounts.length > 0) throw new Error("仅支持在空账本时加载演示数据");
      const ym = monthStr();
      v.accounts = [
        { id: 1, name: "示例储蓄卡", account_type: "bank", currency: "CNY", balance_cents: 18500000, institution: "示例银行", is_liability: false, archived: false, note: "主力卡" },
        { id: 2, name: "货币备用金", account_type: "cash", currency: "CNY", balance_cents: 9200000, institution: "示例基金", is_liability: false, archived: false, note: "应急备用金" },
        { id: 3, name: "家庭信用卡", account_type: "credit", currency: "CNY", balance_cents: 420000, institution: "示例银行", is_liability: true, archived: false, note: "自动还款" },
      ];
      v.transactions = [
        { id: 11, account_id: 1, transfer_to_account_id: null, tx_type: "income", category: "家庭薪资", amount_cents: 3250000, occurred_on: `${ym}-05`, merchant: "示例单位", note: "工资" },
        { id: 12, account_id: 1, transfer_to_account_id: null, tx_type: "expense", category: "住房按揭", amount_cents: 860000, occurred_on: `${ym}-06`, merchant: "示例银行", note: "月供" },
      ];
      v.budgets = [{ id: 21, month: ym, category: "餐饮买菜", limit_cents: 500000 }];
      v.holdings = [
        { id: 31, symbol: "510300", name: "沪深300ETF", asset_class: "equity", market: "A-SHARE", currency: "CNY", quantity: 35000, avg_cost: 3.85, current_price: 4.12 },
        { id: 32, symbol: "513100", name: "纳指100ETF", asset_class: "fund", market: "QDII", currency: "CNY", quantity: 42000, avg_cost: 1.32, current_price: 1.56 },
      ];
      v.decisions = [{ id: 41, title: "提前还贷 vs 留存指数定投", category: "大额财务", status: "pending", estimated_cost_cents: 20000000, pros: "减少利息", cons: "降低流动性", score_impact: 9, score_risk: 3, score_urgency: 6, weighted_score: 7.8, conclusion: "保留6个月备用金后再定" }];
      const soon = new Date(Date.now() + 24 * 86400000).toISOString().slice(0, 10);
      v.resources = [{ id: 51, name: "家用车辆商业保险", resource_type: "保单", owner_label: "家庭共有", valuation_cents: 12000000, renewal_cost_cents: 420000, expires_on: soon, location_hint: "电子归档" }];
      v.disputes = [{ id: 61, title: "大额非计划消费是否必须提前双方确认", category: "财务规则", status: "open", summary: "单笔超3000元未沟通支出引发分歧", boundary_rules: "单笔超3000元非紧急消费需提前24小时协商确认", side_a_label: "甲方", side_b_label: "乙方", created_at: new Date().toISOString() }];
      v.dispute_arguments = [
        { id: 62, dispute_id: 61, author_user_id: me.id, author_name: "甲方示例", party_side: "side_a", arg_type: "bottom_line", title: "事前已约定3000元红线", content: "年初共同定下超3000元需协商规则，本次未告知消费6800元。", weight_claim: 5, created_at: new Date().toISOString() },
        { id: 63, dispute_id: 61, author_user_id: me.id, author_name: "乙方示例", party_side: "side_b", arg_type: "emotion_need", title: "觉得被审计不自由", content: "自己有收入，不想每次消费都被盘问。", weight_claim: 3, created_at: new Date().toISOString() },
      ];
      v.dispute_reflections = [{ id: 64, dispute_id: 61, author_user_id: me.id, author_name: "双方复盘", party_side: "side_a", entry_type: "progress", content: "商定各自保留固定个人零花钱账户，公共账户严守3000元红线。", outcome_rating: 4, happened_on: todayStr(), created_at: new Date().toISOString() }];
      const future = new Date(Date.now() + 45 * 86400000).toISOString().slice(0, 10);
      const nowIso = new Date().toISOString();
      v.projects = [
        { id: 71, title: "家庭应急基金达标计划 (6个月支出)", category: "财务目标", status: "in_progress", progress_pct: 65, owner_user_id: me.id, owner_name: me.display_name, reviewer_user_id: null, reviewer_name: "家庭财务复核人", target_date: future, description: "目标存够12万元货币备用金，专款专用应对突发开销。", created_by: me.id, created_at: nowIso, updated_at: nowIso },
        { id: 72, title: "儿童房与阅读角改造项目", category: "居家建设", status: "in_progress", progress_pct: 40, owner_user_id: me.id, owner_name: me.display_name, reviewer_user_id: null, reviewer_name: "居家验收复核人", target_date: future, description: "定制环保书架与护眼照明，预算控制 1.5 万元内。", created_by: me.id, created_at: nowIso, updated_at: nowIso },
      ];
      v.project_updates = [
        { id: 73, project_id: 71, author_user_id: me.id, author_name: me.display_name, party_side: me.party_side, update_type: "milestone", title: "完成首批资金转入", content: "货币基金已累计存满 9.2 万元，达到阶段性 65%。", progress_pct_snapshot: 65, revision_no: 1, created_at: nowIso, updated_at: nowIso },
        { id: 74, project_id: 72, author_user_id: me.id, author_name: me.display_name, party_side: me.party_side, update_type: "progress", title: "已完成定制尺寸测量", content: "比价两家全屋定制工厂，等待确认板材环保检测报告。", progress_pct_snapshot: 40, revision_no: 1, created_at: nowIso, updated_at: nowIso },
      ];
      v.project_reviews = [
        { id: 75, project_id: 71, reviewer_user_id: me.id, reviewer_name: "家庭财务复核人", reviewer_side: me.party_side, progress_pct_at_review: 65, satisfaction: "partially_satisfied", stance: "reserve", reservation_target: "plan_approach", evidence_basis: "货基账面余额达 9.2 万元(76.7%)，但未按计划分散到国债逆回购或定期存单", comment: "执行进度满意，但对后续资金全部放单一货基的计划/思路持保留意见。", revision_no: 1, created_at: nowIso, updated_at: nowIso },
      ];
      v.nextId = 160;
      await appendLocalHistory(v, "project", 71, "project", 71, "create", me, "创建家庭项目：家庭应急基金达标计划 (65%)", null, v.projects[0]);
      await appendLocalHistory(v, "project_review", 75, "project", 71, "review", me, "加载示例复核：对「家庭应急基金达标计划」的计划/思路持保留意见", null, v.project_reviews[0]);
      saveVault(v);
      return { ok: true };
    }
    if (cleanPath === "/api/status") return { ok: true, mode: "browser-local-vault", version: VERSION, counts: { accounts: v.accounts.length, transactions: v.transactions.length, holdings: v.holdings.length, projects: (v.projects || []).length, disputes: v.disputes.length, immutable_history: (v.immutable_history || []).length } };
    if (cleanPath === "/api/logs") return { ok: true, logs: v.logs || [] };

    throw new Error(`未实现的接口: ${cleanPath}`);
  }

  function computeHoldings(v) {
    return v.holdings.map((h) => {
      const fx = fxMult(h.currency, v.settings);
      const mv = h.quantity * h.current_price, mvCny = mv * fx, costCny = h.quantity * h.avg_cost * fx, pnl = mvCny - costCny;
      return { ...h, market_value: Number(mv.toFixed(2)), market_value_cny: Number(mvCny.toFixed(2)), cost_basis_cny: Number(costCny.toFixed(2)), unrealized_pnl_cny: Number(pnl.toFixed(2)), unrealized_pnl_pct: costCny > 0 ? Number(((pnl / costCny) * 100).toFixed(2)) : 0 };
    });
  }

  function computeRebalance(v, holdings) {
    const total = holdings.reduce((s, h) => s + h.market_value_cny, 0);
    const byClass = {};
    for (const h of holdings) byClass[h.asset_class] = (byClass[h.asset_class] || 0) + h.market_value_cny;
    return v.allocation_targets.map((t) => {
      const val = byClass[t.asset_class] || 0, actual = total > 0 ? (val / total) * 100 : 0, diff = actual - t.target_pct;
      const status = total <= 0 ? "ok" : diff > t.tolerance_pct ? "over" : diff < -t.tolerance_pct ? "under" : "ok";
      return { asset_class: t.asset_class, current_value_cny: Number(val.toFixed(2)), actual_pct: Number(actual.toFixed(2)), target_pct: t.target_pct, tolerance_pct: t.tolerance_pct, diff_pct: Number(diff.toFixed(2)), status, suggested_action_cny: Number(((t.target_pct / 100) * total - val).toFixed(2)) };
    });
  }

  async function api(path, options = {}) {
    if (state.mode === "local") return localApi(path, options);
    const headers = { "Content-Type": "application/json", ...(options.headers || {}) };
    if (state.remoteToken) headers.Authorization = `Bearer ${state.remoteToken}`;
    const res = await fetch(`${state.remoteBase}${path}`, { ...options, headers });
    const data = await res.json().catch(() => ({}));
    if (res.status === 401 && !path.startsWith("/api/auth/")) {
      state.remoteToken = "";
      showAuthGate(true, false);
      throw new Error(data.error || "会话已过期");
    }
    if (!res.ok) throw new Error(data.error || `请求失败 (${res.status})`);
    return data;
  }

  function applyTheme(mode) {
    const val = ["auto", "light", "dark"].includes(mode) ? mode : "auto";
    localStorage.setItem(THEME_KEY, val);
    if (val === "auto") document.documentElement.removeAttribute("data-theme");
    else document.documentElement.setAttribute("data-theme", val);
    const label = val === "auto" ? "自动" : val === "dark" ? "深色" : "浅色";
    if ($("theme-toggle-btn")) $("theme-toggle-btn").textContent = `主题：${label}`;
    if ($("auth-theme-btn")) $("auth-theme-btn").textContent = `主题：${label}`;
  }

  function cycleTheme() {
    const cur = localStorage.getItem(THEME_KEY) || "auto";
    applyTheme(cur === "auto" ? "dark" : cur === "dark" ? "light" : "auto");
  }

  function showToast(msg, isErr = false) {
    const el = $("toast-banner");
    el.textContent = msg;
    el.classList.remove("hidden");
    el.style.borderColor = isErr ? "var(--red)" : "var(--accent)";
    el.style.background = isErr ? "var(--red-soft)" : "var(--accent-soft)";
    clearTimeout(state.toastTimer);
    state.toastTimer = setTimeout(() => el.classList.add("hidden"), 3500);
  }

  function showAuthGate(initialized, authenticated, info = {}) {
    if (authenticated) {
      const gender = info.gender || "unspecified";
      const avatar = info.avatar || defaultAvatarForGender(gender);
      state.user = {
        id: info.user_id || state.user.id || 0,
        username: info.username || "admin",
        display_name: info.display_name || info.username || "admin",
        gender,
        avatar,
        party_side: info.party_side || "side_a",
        is_admin: Boolean(info.is_admin),
      };
      $("auth-gate").classList.add("hidden");
      $("app-shell").classList.remove("hidden");
      $("current-user-avatar").innerHTML = renderAvatarHtml(avatar, state.user.display_name, gender, "avatar-md");
      $("current-user-label").textContent = state.user.display_name;
      const [gTxt, gCls] = GENDER_META[gender] || GENDER_META.unspecified;
      $("current-gender-badge").textContent = gTxt;
      $("current-gender-badge").className = `gender-pill ${gCls}`;
      $("current-side-badge").textContent = SIDE_LABEL[state.user.party_side] || state.user.party_side;
      $("sidebar-family-name").textContent = info.family_name || "HomeOS";
      $("sidebar-mode-badge").textContent = state.mode === "local" ? "GitHub Pages 本地库" : `已连远程：${state.remoteBase}`;
      $("active-origin-text").textContent = state.mode === "local" ? `${window.location.origin} (本地浏览器库)` : state.remoteBase;
      return;
    }
    $("app-shell").classList.add("hidden");
    $("auth-gate").classList.remove("hidden");
    $("setup-panel").classList.toggle("hidden", initialized);
    $("login-panel").classList.toggle("hidden", !initialized);
  }

  async function refreshAuthStatus() {
    try {
      const auth = await api("/api/auth/status");
      if (auth.authenticated) {
        showAuthGate(auth.initialized, true, auth);
        const fam = await api("/api/family/members").catch(() => ({ members: [] }));
        state.familyMembers = fam.members || [];
        await switchTab(state.tab);
      } else {
        showAuthGate(auth.initialized, false, auth);
      }
    } catch (e) {
      showAuthGate(true, false, {});
      $("login-error").textContent = `连接失败：${e.message}`;
      $("login-error").classList.remove("hidden");
    }
  }

  const TAB_META = {
    overview: ["家庭财富总览", "实时汇总现金账户、投资组合、净资产、项目进展、争议裁决与不可篡改审计"],
    finance: ["财务与现金流", "管理多账户余额、日常收支、预算控制与月度储蓄率"],
    invest: ["投资与再平衡", "追踪跨市场持仓盈亏、交易成本与大类资产配置偏离"],
    projects: ["家庭项目与进展追踪", "查看各项目当前进度、追加进展，修改本人提交内容并永久留存不可篡改快照"],
    disputes: ["家庭争议与 AI 五步裁判", "双方独立账号举证道理，AI 分步边界裁决（严禁和稀泥），沉淀事后进展与反思"],
    history: ["不可篡改历史账本", "全局只读审计日志：所有创建/追加/修改内容变更均有改前改后快照与 SHA-256 哈希链保护"],
    decisions: ["家庭决策与资源", "重大事项加权评分决策矩阵，以及保单/房产/订阅到期管理"],
    settings: ["系统设置、家庭成员与 AI 配置", "管理同家庭双账号与邀请码、大模型裁判接口、汇率及数据备份"],
    diagnostics: ["系统调试诊断", "当前运行模式、探针与运行日志"],
  };

  async function switchTab(tab) {
    state.tab = tab;
    document.querySelectorAll("#main-nav .nav-item").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
    document.querySelectorAll(".tab-panel").forEach((p) => { const on = p.id === `tab-${tab}`; p.classList.toggle("hidden", !on); p.classList.toggle("active", on); });
    const meta = TAB_META[tab] || ["HomeOS", ""];
    $("page-title").textContent = meta[0];
    $("page-subtitle").textContent = meta[1];
    if (tab === "overview") await renderOverview();
    if (tab === "finance") await renderFinance();
    if (tab === "invest") await renderInvest();
    if (tab === "projects") await renderProjectsTab();
    if (tab === "disputes") await renderDisputesTab();
    if (tab === "history") await renderHistoryTab();
    if (tab === "decisions") await renderDecisionsTab();
    if (tab === "settings") await renderSettings();
    if (tab === "diagnostics") await renderDiagnostics();
  }

  function switchSubtab(group, subtabId) {
    const box = $(`${group}-subtabs`);
    box.querySelectorAll(".subtab").forEach((b) => b.classList.toggle("active", b.dataset.subtab === subtabId));
    box.parentElement.querySelectorAll(".subtab-panel").forEach((p) => { const on = p.id === `subtab-${subtabId}`; p.classList.toggle("hidden", !on); p.classList.toggle("active", on); });
  }

  async function renderOverview() {
    const [ov, cf] = await Promise.all([api("/api/overview"), api("/api/finance/cashflow?months=6")]);
    const k = ov.kpis;
    $("overview-kpis").innerHTML = [
      ["家庭总财富(含资源估值)", `¥${fmtCents(k.total_wealth_cents)}`, "流动净资产 + 实物/保单估值"],
      ["流动净资产", `¥${fmtCents(k.liquid_net_worth_cents)}`, `现金 ¥${fmtCents(k.cash_assets_cents)} · 负债 ¥${fmtCents(k.liabilities_cents)}`],
      ["投资总市值", `¥${fmtCents(k.invest_assets_cents)}`, `未实现盈亏 ${k.invest_pnl_cny >= 0 ? "+" : ""}¥${fmtMoney(k.invest_pnl_cny)}`],
      [`本月结余 (${ov.month})`, `¥${fmtCents(k.month_net_cents)}`, `项目 ${k.active_projects_count || 0} · 争议 ${k.open_disputes_count || 0} · 历史 ${k.history_count || 0}`],
    ].map(([l, v, s]) => `<div class="kpi-card"><div class="kpi-label">${esc(l)}</div><div class="kpi-val">${esc(v)}</div><div class="kpi-sub">${esc(s)}</div></div>`).join("");
    renderCashflowSvg($("overview-cashflow-chart"), cf.series || []);
    renderAllocationSvg($("overview-allocation-chart"), ov.rebalance || []);
    $("overview-decisions").innerHTML = ov.pending_decisions.length ? ov.pending_decisions.map((d) => `<div class="card" style="margin-bottom:8px;padding:10px 12px;"><div style="display:flex;justify-content:space-between;"><strong>${esc(d.title)}</strong><span class="badge warn">评分 ${d.weighted_score}</span></div><div class="muted" style="font-size:12px;">${esc(d.category)} · ¥${fmtCents(d.estimated_cost_cents)}</div></div>`).join("") : `<p class="muted">暂无待决事项，可去「设置」一键加载演示数据。</p>`;
    $("overview-resources").innerHTML = ov.expiring_resources.length ? ov.expiring_resources.map((r) => `<div class="card" style="margin-bottom:8px;padding:10px 12px;"><div style="display:flex;justify-content:space-between;"><strong>${esc(r.name)}</strong><span class="badge warn">${r.days_until_expiry} 天后到期</span></div><div class="muted" style="font-size:12px;">${esc(r.resource_type)} · ${esc(r.expires_on)}</div></div>`).join("") : `<p class="muted">60 天内无即将到期资源。</p>`;
  }

  function renderCashflowSvg(el, series) {
    if (!series.length) { el.innerHTML = `<span class="muted">暂无流水数据</span>`; return; }
    const w = 420, h = 190, padL = 12, padB = 26, maxVal = Math.max(1, ...series.map((s) => Math.max(s.income_cents, s.expense_cents))), slotW = (w - padL * 2) / series.length, barW = Math.min(18, slotW * 0.34);
    el.innerHTML = `<svg viewBox="0 0 ${w} ${h}" width="100%" height="190">${series.map((s, i) => {
      const x0 = padL + i * slotW + slotW * 0.16, ih = Math.round((s.income_cents / maxVal) * (h - padB - 20)), eh = Math.round((s.expense_cents / maxVal) * (h - padB - 20));
      return `<rect x="${x0}" y="${h - padB - ih}" width="${barW}" height="${ih}" rx="3" fill="#059669"></rect><rect x="${x0 + barW + 3}" y="${h - padB - eh}" width="${barW}" height="${eh}" rx="3" fill="#dc2626"></rect><text x="${x0 + barW}" y="${h - 8}" text-anchor="middle" font-size="10" fill="currentColor" opacity="0.7">${esc(s.month.slice(5))}</text>`;
    }).join("")}</svg>`;
  }

  function renderAllocationSvg(el, items) {
    const active = items.filter((i) => i.current_value_cny > 0);
    if (!active.length) { el.innerHTML = `<span class="muted">暂无持仓资产</span>`; return; }
    const colors = { equity: "#0f766e", fund: "#2563eb", bond: "#059669", cash: "#d97706", other: "#7c3aed" }, total = active.reduce((a, b) => a + b.current_value_cny, 0);
    let offset = 0; const r = 56, c = 2 * Math.PI * r;
    const segs = active.map((i) => { const dash = (i.current_value_cny / total) * c; const s = `<circle cx="80" cy="85" r="${r}" fill="none" stroke="${colors[i.asset_class] || "#64748b"}" stroke-width="22" stroke-dasharray="${dash} ${c - dash}" stroke-dashoffset="${-offset}" transform="rotate(-90 80 85)"></circle>`; offset += dash; return s; }).join("");
    const legend = active.map((i) => `<div style="display:flex;align-items:center;gap:6px;font-size:12px;"><span style="width:10px;height:10px;border-radius:3px;background:${colors[i.asset_class] || "#64748b"};"></span><span>${esc(CLASS_LABEL[i.asset_class] || i.asset_class)}</span><strong>${i.actual_pct.toFixed(1)}%</strong></div>`).join("");
    el.innerHTML = `<div style="display:flex;align-items:center;gap:18px;flex-wrap:wrap;justify-content:center;"><svg viewBox="0 0 160 170" width="150" height="160">${segs}</svg><div class="stack-sm">${legend}</div></div>`;
  }

  async function renderFinance() {
    const res = await api("/api/finance/accounts");
    state.accounts = res.items || [];
    const sel = $("tx-filter-account"), prev = sel.value;
    sel.innerHTML = `<option value="">全部账户</option>` + state.accounts.map((a) => `<option value="${a.id}">${esc(a.name)}</option>`).join("");
    sel.value = prev;
    $("accounts-grid").innerHTML = state.accounts.length ? state.accounts.map((a) => `<div class="card"><div class="card-header"><strong>${esc(a.name)}</strong><span class="badge ${a.is_liability ? "danger" : "ok"}">${esc(ACCOUNT_TYPE_LABEL[a.account_type] || a.account_type)}</span></div><div class="kpi-val ${a.is_liability ? "neg" : ""}">${a.is_liability ? "待还 " : ""}${esc(a.currency)} ${fmtCents(a.balance_cents)}</div><div class="muted" style="font-size:12px;margin:6px 0;">${esc(a.institution || "")} ${esc(a.note || "")}</div><div class="btn-group"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editAccount(${a.id})" type="button">编辑</button><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteAccount(${a.id})" type="button">删除</button></div></div>`).join("") : `<div class="card muted">暂无账户</div>`;
    await Promise.all([loadTransactions(), loadBudgets(), loadCashflow()]);
  }

  async function loadTransactions() {
    const p = new URLSearchParams();
    if ($("tx-filter-month").value) p.set("month", $("tx-filter-month").value);
    if ($("tx-filter-account").value) p.set("account_id", $("tx-filter-account").value);
    if ($("tx-filter-type").value) p.set("tx_type", $("tx-filter-type").value);
    if ($("tx-filter-q").value.trim()) p.set("q", $("tx-filter-q").value.trim());
    const res = await api(`/api/finance/transactions?${p.toString()}`), tl = { income: "收入", expense: "支出", transfer: "转账" };
    $("tx-tbody").innerHTML = (res.items || []).length ? res.items.map((t) => `<tr><td>${esc(t.occurred_on)}</td><td><span class="badge">${tl[t.tx_type] || t.tx_type}</span></td><td>${esc(t.category)}</td><td>${t.tx_type === "transfer" ? `${esc(t.account_name)} → ${esc(t.transfer_to_account_name || "")}` : esc(t.account_name)}</td><td>${esc(t.merchant || t.note || "-")}</td><td class="num ${t.tx_type === "income" ? "pos" : t.tx_type === "expense" ? "neg" : ""}">${t.tx_type === "income" ? "+" : t.tx_type === "expense" ? "-" : ""}¥${fmtCents(t.amount_cents)}</td><td><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteTx(${t.id})" type="button">删除</button></td></tr>`).join("") : `<tr><td colspan="7" class="muted">暂无流水</td></tr>`;
  }

  async function loadBudgets() {
    const m = $("budget-month").value || monthStr(), res = await api(`/api/finance/budgets?month=${encodeURIComponent(m)}`);
    $("budgets-list").innerHTML = (res.items || []).length ? res.items.map((b) => `<div class="card"><div class="card-header"><strong>${esc(b.category)}</strong><span class="badge ${b.over_budget ? "danger" : "ok"}">${b.usage_pct.toFixed(1)}%</span></div><div style="font-size:13px;">已用 ¥${fmtCents(b.spent_cents)} / 限额 ¥${fmtCents(b.limit_cents)}</div><div class="progress-track"><div class="progress-fill ${b.over_budget ? "over" : ""}" style="width:${Math.min(100, b.usage_pct)}%"></div></div><div style="display:flex;justify-content:space-between;"><span class="muted" style="font-size:12px;">剩余 ¥${fmtCents(b.remaining_cents)}</span><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteBudget(${b.id})" type="button">删除</button></div></div>`).join("") : `<div class="card muted">本月未设置预算</div>`;
  }

  async function loadCashflow() {
    const res = await api("/api/finance/cashflow?months=12");
    $("cashflow-tbody").innerHTML = (res.series || []).length ? res.series.slice().reverse().map((s) => `<tr><td>${esc(s.month)}</td><td class="num pos">¥${fmtCents(s.income_cents)}</td><td class="num neg">¥${fmtCents(s.expense_cents)}</td><td class="num ${s.net_cents >= 0 ? "pos" : "neg"}">¥${fmtCents(s.net_cents)}</td><td class="num">${s.savings_rate_pct.toFixed(1)}%</td></tr>`).join("") : `<tr><td colspan="5" class="muted">暂无现金流统计</td></tr>`;
    $("cashflow-active-month").textContent = res.active_month || "";
    $("cashflow-categories").innerHTML = (res.expense_categories || []).length ? res.expense_categories.map((c) => `<div style="margin-bottom:10px;"><div style="display:flex;justify-content:space-between;font-size:13px;"><span>${esc(c.category)}</span><span>¥${fmtCents(c.amount_cents)} (${c.share_pct.toFixed(1)}%)</span></div><div class="progress-track"><div class="progress-fill" style="width:${Math.min(100, c.share_pct)}%"></div></div></div>`).join("") : `<p class="muted">当月暂无支出分类数据。</p>`;
  }

  async function renderInvest() {
    const [sum, holdRes, tradeRes, targetRes] = await Promise.all([api("/api/invest/summary"), api("/api/invest/holdings"), api("/api/invest/trades"), api("/api/invest/targets")]);
    state.holdings = holdRes.items || []; state.targets = targetRes.items || [];
    $("invest-kpis").innerHTML = [
      ["持仓总市值(CNY)", `¥${fmtMoney(sum.total_market_value_cny)}`, `${sum.holdings_count} 只标的`],
      ["总投入成本", `¥${fmtMoney(sum.total_cost_cny)}`, `累计分红 ¥${fmtMoney(sum.total_dividends_cny)}`],
      ["未实现盈亏", `${sum.unrealized_pnl_cny >= 0 ? "+" : ""}¥${fmtMoney(sum.unrealized_pnl_cny)}`, `收益率 ${sum.unrealized_pnl_pct.toFixed(2)}%`],
      ["前五大集中度", `${sum.top5_concentration_pct.toFixed(1)}%`, "分散度参考"],
    ].map(([l, v, s]) => `<div class="kpi-card"><div class="kpi-label">${esc(l)}</div><div class="kpi-val">${esc(v)}</div><div class="kpi-sub">${esc(s)}</div></div>`).join("");
    $("holdings-tbody").innerHTML = state.holdings.length ? state.holdings.map((h) => `<tr><td><strong>${esc(h.symbol)}</strong> ${esc(h.name)}</td><td><span class="badge">${esc(CLASS_LABEL[h.asset_class] || h.asset_class)}</span></td><td>${esc(h.market)} / ${esc(h.currency)}</td><td class="num">${h.quantity}</td><td class="num">${fmtMoney(h.avg_cost)}</td><td class="num">${fmtMoney(h.current_price)}</td><td class="num">¥${fmtMoney(h.market_value_cny)}</td><td class="num ${h.unrealized_pnl_cny >= 0 ? "pos" : "neg"}">${h.unrealized_pnl_cny >= 0 ? "+" : ""}¥${fmtMoney(h.unrealized_pnl_cny)}</td><td><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editHolding(${h.id})" type="button">编辑</button> <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteHolding(${h.id})" type="button">删除</button></td></tr>`).join("") : `<tr><td colspan="9" class="muted">暂无持仓</td></tr>`;
    const sl = { buy: "买入", sell: "卖出", dividend: "分红" };
    $("trades-tbody").innerHTML = (tradeRes.items || []).length ? tradeRes.items.map((t) => `<tr><td>${esc(t.traded_on)}</td><td>${esc(t.symbol)} ${esc(t.holding_name)}</td><td><span class="badge">${sl[t.side] || t.side}</span></td><td class="num">${t.quantity}</td><td class="num">${fmtMoney(t.price)}</td><td class="num">${fmtMoney(t.fee)}</td><td class="num">${fmtMoney(t.total_amount)}</td><td>${esc(t.note || "-")}</td><td><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteTrade(${t.id})" type="button">删除</button></td></tr>`).join("") : `<tr><td colspan="9" class="muted">暂无交易记录</td></tr>`;
    const sm = { ok: `<span class="badge ok">均衡</span>`, over: `<span class="badge danger">超配</span>`, under: `<span class="badge warn">低配</span>` };
    $("rebalance-tbody").innerHTML = (sum.rebalance || []).map((r) => `<tr><td>${esc(CLASS_LABEL[r.asset_class] || r.asset_class)}</td><td class="num">¥${fmtMoney(r.current_value_cny)}</td><td class="num">${r.actual_pct.toFixed(1)}%</td><td class="num">${r.target_pct.toFixed(1)}%</td><td class="num">${r.diff_pct >= 0 ? "+" : ""}${r.diff_pct.toFixed(1)}%</td><td>${sm[r.status] || r.status}</td><td class="num">${r.suggested_action_cny >= 0 ? `+¥${fmtMoney(r.suggested_action_cny)}` : `-¥${fmtMoney(Math.abs(r.suggested_action_cny))}`}</td></tr>`).join("");
    $("targets-editor").innerHTML = state.targets.map((t) => `<div class="field-row" data-target-class="${esc(t.asset_class)}"><label>${esc(CLASS_LABEL[t.asset_class] || t.asset_class)}</label><div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;"><input class="target-pct-input" type="number" step="0.5" value="${t.target_pct}" /><input class="target-tol-input" type="number" step="0.5" value="${t.tolerance_pct}" /></div></div>`).join("");
  }

  const PROVIDER_LABEL = { openai_compatible: "OpenAI 兼容", anthropic: "Anthropic Claude", gemini: "Google Gemini" };
  const LLM_PRESETS = {
    deepseek: { name: "DeepSeek Chat", provider: "openai_compatible", base_url: "https://api.deepseek.com/v1", model_name: "deepseek-chat" },
    openai: { name: "OpenAI GPT-4o-mini", provider: "openai_compatible", base_url: "https://api.openai.com/v1", model_name: "gpt-4o-mini" },
    anthropic: { name: "Claude Sonnet", provider: "anthropic", base_url: "https://api.anthropic.com/v1", model_name: "claude-sonnet-4-20250514" },
    gemini: { name: "Gemini 2.5 Flash", provider: "gemini", base_url: "https://generativelanguage.googleapis.com/v1beta", model_name: "gemini-2.5-flash" },
    glm: { name: "智谱 GLM-4", provider: "openai_compatible", base_url: "https://open.bigmodel.cn/api/paas/v4", model_name: "glm-4-plus" },
    qwen: { name: "通义千问 Qwen", provider: "openai_compatible", base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1", model_name: "qwen-plus" },
  };

  async function renderDisputesTab() {
    const [res, llmRes, contractRes] = await Promise.all([api("/api/disputes"), api("/api/llm/profiles").catch(() => ({ items: [] })), api("/api/contracts").catch(() => ({ items: [] }))]);
    state.llmProfiles = llmRes.items || [];
    state.disputes = res.items || [];
    const contracts = contractRes.items || [];
    if ($("contracts-list")) {
      $("contracts-list").innerHTML = contracts.length
        ? contracts.map((c) => `<div class="card"><div class="card-header"><div><strong>${esc(c.title)}</strong><div class="muted" style="font-size:12px;">分类：${esc(c.category)} · ${c.status === "active" ? "生效中" : "已归档"}</div></div><span class="badge ${c.status === "active" ? "ok" : ""}">${c.status === "active" ? "已立契约" : "已归档"}</span></div><div style="font-size:13px;margin:6px 0;"><strong>如果：</strong>${esc(c.if_trigger)}</div><div style="font-size:13px;margin:6px 0;"><strong>那么：</strong>${esc(c.then_rule)}</div><div class="muted" style="font-size:11px;display:flex;justify-content:space-between;align-items:center;margin-top:8px;"><span>双方签署：${c.agreed_by_a ? "甲✓" : "甲待"} / ${c.agreed_by_b ? "乙✓" : "乙待"}</span>${c.status === "active" ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.archiveContract(${c.id})" type="button">归档废止</button>` : ""}</div></div>`).join("")
        : `<div class="card muted">暂无家庭契约。争议签字翻篇后将自动沉淀至此。</div>`;
    }
    if (!state.disputes.length) {
      state.activeDisputeId = null;
      $("dispute-list").innerHTML = `<div class="card muted">暂无争议事项</div>`;
      $("dispute-detail-pane").innerHTML = `<div class="card muted">点击右上角发起新争议事项，或去设置加载演示数据。</div>`;
      return;
    }
    if (!state.activeDisputeId || !state.disputes.some((d) => d.id === state.activeDisputeId)) state.activeDisputeId = state.disputes[0].id;
    const stM = { open: ["待裁决", "warn"], ruled: ["已裁决跟踪", "ok"], resolved: ["已解决", "ok"], archived: ["归档", ""] };
    $("dispute-list").innerHTML = state.disputes.map((d) => {
      const [stT, stC] = stM[d.status] || [d.status, ""];
      const rt = d.latest_ruling ? `${d.latest_ruling.ratio_side_a}% : ${d.latest_ruling.ratio_side_b}%` : "未裁决";
      const tag = d.is_sealed ? `<span class="badge ok">🔒 已翻篇</span>` : (d.blind_mode && !d.blind_unlocked ? `<span class="badge warn">🙈 双盲中</span>` : "");
      return `<button class="dispute-item ${d.id === state.activeDisputeId ? "active" : ""}" onclick="window.__homeos.selectDispute(${d.id})" type="button"><div style="display:flex;justify-content:space-between;"><strong>${esc(d.title)}</strong><span class="badge ${stC}">${stT}</span></div><div class="muted" style="font-size:12px;">${esc(d.side_a_label)}(${d.side_a_count}) vs ${esc(d.side_b_label)}(${d.side_b_count}) · ${rt} ${tag}</div></button>`;
    }).join("");
    await loadDisputeDetail(state.activeDisputeId);
  }

  async function loadDisputeDetail(id) {
    const res = await api(`/api/disputes/${id}`);
    state.activeDisputeDetail = res;
    const d = res.dispute, args = res.arguments || [], rulings = res.rulings || [], refs = res.reflections || [], matchingContracts = res.matching_contracts || [];
    if (state.activeRulingIdx >= rulings.length) state.activeRulingIdx = 0;

    const wizardHtml = `<div class="wizard-steps">
      <div class="wizard-step done">1. 定焦议题</div>
      <div class="wizard-step ${!d.blind_mode || d.blind_unlocked ? "done" : "active"}">2. 双盲各自陈述</div>
      <div class="wizard-step ${d.is_sealed || rulings.length ? "done" : (d.blind_unlocked && args.length ? "active" : "")}">3. 事实对齐</div>
      <div class="wizard-step ${d.is_sealed ? "done" : (rulings.length ? "active" : "")}">4. AI 边界裁决</div>
      <div class="wizard-step ${d.is_sealed ? "done" : (rulings.length ? "active" : "")}">5. 签字翻篇立契约</div>
    </div>`;

    const contractHintHtml = matchingContracts.length
      ? `<div class="notice" style="font-size:12px;margin-bottom:10px;"><strong>📜 本类目已有生效家庭契约：</strong>${matchingContracts.map((c) => `<div>• <strong>${esc(c.title)}</strong>：若 ${esc(c.if_trigger)} → 则 ${esc(c.then_rule)}</div>`).join("")}</div>` : "";

    const agreedArgs = args.filter((a) => a.fact_ack_status === "agreed"), disputedOrPending = args.filter((a) => a.fact_ack_status !== "agreed");
    const consensusHtml = d.blind_unlocked
      ? `<div class="consensus-strip"><div class="consensus-box"><strong style="color:var(--ok,#16a34a);">✓ 已对齐事实 (${agreedArgs.length})</strong><div class="muted" style="margin-top:4px;">${agreedArgs.length ? agreedArgs.map((a) => esc(a.title)).join(" · ") : "尚无双方确认一致的事实"}</div></div><div class="consensus-box"><strong style="color:var(--gold,#d97706);">⚡ 待核查焦点 (${disputedOrPending.length})</strong><div class="muted" style="margin-top:4px;">${disputedOrPending.length ? disputedOrPending.map((a) => esc(a.title)).join(" · ") : "已全部对齐"}</div></div></div>` : "";

    const blindBannerHtml = d.blind_mode && !d.blind_unlocked
      ? `<div class="notice" style="margin-bottom:10px;display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;"><div><strong>🙈 双盲冷静陈述中</strong>：对方已写 ${d.hidden_opponent_count || 0} 条道理（暂隐藏内容）。状态：${esc(d.side_a_label)} ${d.side_a_ready ? "已亮牌✓" : "整理中"} · ${esc(d.side_b_label)} ${d.side_b_ready ? "已亮牌✓" : "整理中"}</div><button class="btn btn-primary btn-sm" onclick="window.__homeos.markDisputeReady()" type="button">整理完毕 · 亮牌对齐</button></div>` : "";

    const ackBadge = (a) => a.fact_ack_status === "agreed" ? `<span class="badge ok">✓ 认可事实</span>` : (a.fact_ack_status === "disputed" ? `<span class="badge danger" title="${esc(a.fact_ack_note || "")}">✗ 有异议:${esc(a.fact_ack_note || "")}</span>` : `<span class="badge">待核验</span>`);

    const renderArgs = (list) => list.length ? list.map((a) => {
      const mem = memberByIdOrName(a.author_user_id, a.author_name);
      const av = renderAvatarHtml(mem?.avatar, a.author_name, mem?.gender || (a.party_side === "side_b" ? "female" : "male"), "avatar-xs");
      const refsHtml = (a.refs && a.refs.length) ? `<div class="ref-chip-list">${a.refs.map((r, idx) => `<button type="button" class="ref-chip" onclick="window.__homeos.previewRefChip(${a.id}, ${idx})">📎 ${esc(r.label)}</button>`).join("")}</div>` : "";
      const ackBtns = !d.is_sealed && a.can_ack ? `<div class="btn-group"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.ackArgFact(${a.id}, 'agreed')" type="button">✓ 认可</button><button class="btn btn-ghost btn-sm" onclick="window.__homeos.ackArgFact(${a.id}, 'disputed')" type="button">✗ 异议</button></div>` : "";
      return `<div class="arg-card"><div style="display:flex;justify-content:space-between;gap:6px;flex-wrap:wrap;"><strong>${esc(a.title)}</strong><div style="display:flex;gap:4px;">${ackBadge(a)}<span class="badge">${esc(ARG_TYPE_LABEL[a.arg_type] || a.arg_type)} · 权重${a.weight_claim}</span></div></div><div style="font-size:13px;margin:6px 0;white-space:pre-wrap;">${esc(a.content)}</div>${refsHtml}<div style="display:flex;justify-content:space-between;font-size:11px;gap:6px;flex-wrap:wrap;" class="muted"><span style="display:inline-flex;align-items:center;gap:5px;">${av}提出：${esc(a.author_name)}</span>${!d.is_sealed && a.can_edit ? `<div class="btn-group"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editArg(${a.id})" type="button">编辑</button><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteArg(${a.id})" type="button">删除</button></div>` : (ackBtns || `<span>${d.is_sealed ? "（已封存）" : "（对方陈述只读）"}</span>`)}</div></div>`;
    }).join("") : `<div class="muted" style="font-size:13px;">${d.blind_mode && !d.blind_unlocked ? "双盲亮牌前仅显示己方陈述" : "暂未提交道理"}</div>`;
    const r = rulings[state.activeRulingIdx] || null;
    const vb = { accepted: `<span class="badge ok">采信</span>`, partial: `<span class="badge warn">部分采信</span>`, rejected: `<span class="badge danger">驳回</span>` };
    const cb = { compliant: `<span class="badge ok">合规</span>`, tense: `<span class="badge warn">紧绷</span>`, breached: `<span class="badge danger">越界</span>` };
    const rHtml = r ? `
      <div class="muted" style="font-size:12px;margin-bottom:8px;">第 ${r.round_no} 轮 · ${esc(r.engine)} (${esc(r.model_name)})</div>
      <div class="step-box"><div class="step-title">第 1 步 · 事实与情绪剥离</div><div style="font-size:12px;"><strong>分歧：</strong>${esc(r.step1_facts_emotions.core_conflict)}</div><div style="font-size:12px;"><strong>${esc(d.side_a_label)}事实：</strong>${esc((r.step1_facts_emotions.side_a_facts || []).join("；") || "无")}</div><div style="font-size:12px;"><strong>${esc(d.side_b_label)}事实：</strong>${esc((r.step1_facts_emotions.side_b_facts || []).join("；") || "无")}</div><div style="font-size:12px;color:var(--gold);"><strong>情绪/待举证：</strong>${esc((r.step1_facts_emotions.emotional_or_unverified || []).join("；") || "无")}</div></div>
      <div class="step-box"><div class="step-title">第 2 步 · 边界规则逐项核验</div>${(r.step2_boundary_checks || []).map((c) => `<div style="font-size:12px;margin-bottom:4px;">${cb[c.status] || c.status} <strong>${esc(c.dimension)}</strong> — ${esc(c.detail)}</div>`).join("")}</div>
      <div class="step-box"><div class="step-title">第 3 步 · 逐条道理采信与驳回</div><div class="table-wrap"><table class="data-table"><thead><tr><th>归属</th><th>论点</th><th>判定</th><th>理由</th></tr></thead><tbody>${(r.step3_point_rulings || []).map((p) => `<tr><td>${esc(p.party_side === "side_a" ? d.side_a_label : d.side_b_label)}</td><td>${esc(p.title)}</td><td>${vb[p.verdict] || p.verdict}</td><td style="white-space:normal;">${esc(p.reason)}</td></tr>`).join("")}</tbody></table></div></div>
      <div class="step-box" style="border-color:var(--accent);"><div class="step-title">第 4 步 · 非对称裁决与反和稀泥结论（主支持：${esc(r.primary_supported_side === "side_a" ? d.side_a_label : d.side_b_label)}）</div><div class="ratio-bar"><div class="ratio-a" style="width:${r.ratio_side_a}%">${esc(d.side_a_label)} ${r.ratio_side_a}%</div><div class="ratio-b" style="width:${r.ratio_side_b}%">${esc(d.side_b_label)} ${r.ratio_side_b}%</div></div><div style="font-size:13px;font-weight:600;">${esc(r.decisive_verdict)}</div><div class="muted" style="font-size:12px;margin-top:4px;">${esc(r.anti_fence_sitting_note)}</div></div>
      <div class="step-box"><div class="step-title">第 5 步 · 可执行动作与复盘日（${esc(r.review_date)}）</div><div style="font-size:12px;"><strong>${esc(d.side_a_label)}：</strong>${esc((r.action_items.side_a_actions || []).join("；"))}</div><div style="font-size:12px;"><strong>${esc(d.side_b_label)}：</strong>${esc((r.action_items.side_b_actions || []).join("；"))}</div><div style="font-size:12px;"><strong>规则沉淀：</strong>${esc(r.action_items.shared_rule_update)}</div></div>
    ` : `<div class="muted">点击「发起 AI 分步裁决」生成五步边界裁决书。</div>`;

    const closureCardHtml = d.is_sealed
      ? `<div class="card"><div class="card-header"><h3>🔒 争议已翻篇封存</h3><span class="sealed-stamp">已结案 · 不可再翻旧账</span></div><div class="muted" style="font-size:13px;">双方已签字确认结案，原论点已锁定不可篡改，并已沉淀至「已生效家庭契约墙」。</div></div>`
      : `<div class="card"><div class="card-header"><h3>签字翻篇与「If-Then」家庭契约</h3><span class="badge">${esc(d.side_a_label)} ${d.side_a_closed ? "已签✓" : "待签"} · ${esc(d.side_b_label)} ${d.side_b_closed ? "已签✓" : "待签"}</span></div><div class="field-row"><label>契约标题</label><input id="close-contract-title" value="${esc(d.title)}约定" /></div><div class="field-row"><label>如果(触发)</label><input id="close-if-trigger" placeholder="如：单笔家庭非刚需支出超过 1000 元时" /></div><div class="field-row"><label>那么(执行)</label><input id="close-then-rule" placeholder="如：提前在 HomeOS 同步说明并经另一方确认后再付款" /></div><div style="display:flex;justify-content:flex-end;margin-top:8px;"><button class="btn btn-primary btn-sm" onclick="window.__homeos.signDisputeClose()" type="button">同意结案并翻篇签字</button></div></div>`;

    const refHtml = refs.length ? refs.map((f) => `<div class="arg-card"><div style="display:flex;justify-content:space-between;"><div><span class="badge ok">${esc(REFL_TYPE_LABEL[f.entry_type] || f.entry_type)}</span> <strong>${esc(f.author_name)}</strong></div><span class="muted" style="font-size:12px;">${esc(f.happened_on)} · 评分${f.outcome_rating}/5</span></div><div style="font-size:13px;margin:6px 0;">${esc(f.content)}</div>${f.can_delete ? `<button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteReflection(${f.id})" type="button">删除</button>` : ""}</div>`).join("") : `<div class="muted">尚无事后进展或反思记录。</div>`;

    $("dispute-detail-pane").innerHTML = `
      ${wizardHtml}${contractHintHtml}${blindBannerHtml}${consensusHtml}
      <div class="card"><div class="card-header"><div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;"><h3 style="margin:0;">${esc(d.title)}</h3>${d.is_sealed ? `<span class="sealed-stamp">🔒 已翻篇</span>` : ""}</div><div class="btn-group">${!d.is_sealed ? `<button class="btn btn-secondary btn-sm" onclick="window.__homeos.editDispute()" type="button">编辑</button>` : ""}<button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteDispute(${d.id})" type="button">删除</button></div></div><div class="muted" style="font-size:12px;margin-bottom:6px;">${esc(d.category)} · 当前身份：${esc(state.user.display_name)} (${esc(SIDE_LABEL[state.user.party_side] || state.user.party_side)})</div><div style="font-size:13px;margin-bottom:6px;">${esc(d.summary || "")}</div><div class="notice" style="font-size:12px;"><strong>预设边界：</strong>${esc(d.boundary_rules || "尚未设定")}</div></div>
      <div class="card"><div class="card-header"><h3>双方道理与证据陈列</h3>${!d.is_sealed ? `<button class="btn btn-primary btn-sm" onclick="window.__homeos.openArgModal(null)" type="button">+ 添加我的道理</button>` : ""}</div><div class="two-col-grid" style="margin-bottom:0;"><div><h4 style="margin:0 0 8px;color:var(--accent);">${esc(d.side_a_label)}</h4>${renderArgs(args.filter((a) => a.party_side === "side_a"))}</div><div><h4 style="margin:0 0 8px;color:var(--gold);">${esc(d.side_b_label)}</h4>${renderArgs(args.filter((a) => a.party_side === "side_b"))}</div></div></div>
      <div class="card"><div class="card-header"><h3>AI 五步边界裁决</h3><div class="btn-group"><select id="ai-profile-select" style="width:auto;"><option value="auto">智能默认(默认大模型优先)</option>${(state.llmProfiles || []).map((p) => `<option value="profile:${p.id}" ${p.is_default ? "selected" : ""}>${p.is_default ? "★ " : ""}${esc(p.name)} · ${esc(p.model_name)}</option>`).join("")}<option value="rules">内置五步规则引擎</option></select><button class="btn btn-primary btn-sm" onclick="window.__homeos.runAdjudicate()" type="button">发起 AI 分步裁决</button></div></div>${rHtml}</div>
      ${closureCardHtml}
      <div class="card"><div class="card-header"><h3>事后进展追踪与复盘反思</h3><button class="btn btn-secondary btn-sm" onclick="window.__homeos.openReflectionModal()" type="button">+ 补充进展 / 反思</button></div>${refHtml}</div>
    `;
  }

  const PROJ_STATUS_LABEL = {
    planning: ["规划中", "warn"],
    in_progress: ["进行中", "ok"],
    paused: ["暂停", "danger"],
    completed: ["已完成", "ok"],
    archived: ["已归档", ""],
  };
  const UPD_TYPE_LABEL = { progress: "常规进展", milestone: "重要里程碑", blocker: "阻碍/风险", note: "备忘补充" };
  const SAT_LABEL = { satisfied: ["满意", "ok"], partially_satisfied: ["部分满意", "warn"], unsatisfied: ["不满意", "danger"] };
  const STANCE_LABEL = { approve: ["认可", "ok"], oppose: ["反对", "danger"], reserve: ["持保留意见", "warn"] };
  const RES_TARGET_LABEL = { result_progress: "针对效果 / 进度", plan_approach: "针对计划 / 思路", both: "效果与计划均有保留" };

  function renderReviewSummaryBadge(p) {
    if (!p.latest_review_stance) return `<span class="badge">待复核</span>`;
    const [stTxt, stCls] = STANCE_LABEL[p.latest_review_stance] || [p.latest_review_stance, ""];
    const [satTxt] = SAT_LABEL[p.latest_review_satisfaction] || [p.latest_review_satisfaction || "", ""];
    const targetTxt = p.latest_review_stance === "reserve" && p.latest_review_reservation_target ? `(${RES_TARGET_LABEL[p.latest_review_reservation_target] || p.latest_review_reservation_target})` : "";
    return `<span class="badge ${stCls}">${stTxt}${targetTxt} · ${satTxt}</span>`;
  }

  async function renderProjectsTab() {
    const [res, fam] = await Promise.all([api("/api/projects"), api("/api/family/members").catch(() => ({ members: [] }))]);
    state.familyMembers = fam.members || [];
    state.projects = res.items || [];
    if (!state.projects.length) {
      state.activeProjectId = null;
      $("project-list").innerHTML = `<div class="card muted">暂无家庭项目，点击右上角「新建家庭项目」。</div>`;
      $("project-detail-pane").innerHTML = `<div class="card muted">创建家庭项目后，可明确区分负责人与复核人，追踪进度与立场依据。</div>`;
      return;
    }
    if (!state.activeProjectId || !state.projects.some((p) => p.id === state.activeProjectId)) state.activeProjectId = state.projects[0].id;
    $("project-list").innerHTML = state.projects.map((p) => {
      const [stTxt, stCls] = PROJ_STATUS_LABEL[p.status] || [p.status, ""];
      return `<button class="dispute-item ${p.id === state.activeProjectId ? "active" : ""}" onclick="window.__homeos.selectProject(${p.id})" type="button">
        <div style="display:flex;justify-content:space-between;gap:6px;margin-bottom:4px;"><strong>${esc(p.title)}</strong><span class="badge ${stCls}">${stTxt}</span></div>
        <div class="progress-track" style="margin:6px 0;"><div class="progress-fill" style="width:${Math.min(100, p.progress_pct)}%"></div></div>
        <div class="muted" style="font-size:11px;">负责：${esc(p.owner_name)} · 复核：${esc(p.reviewer_name || "未指定")} · 进度 ${p.progress_pct}%</div>
        <div style="margin-top:4px;display:flex;justify-content:space-between;align-items:center;gap:4px;">${renderReviewSummaryBadge(p)}<span class="muted" style="font-size:11px;">进展 ${p.updates_count} · 复核 ${p.reviews_count || 0}</span></div>
      </button>`;
    }).join("");
    await loadProjectDetail(state.activeProjectId);
  }

  async function loadProjectDetail(projectId) {
    const res = await api(`/api/projects/${projectId}`);
    state.activeProjectDetail = res;
    const p = res.project, updates = res.updates || [], reviews = res.reviews || [], history = res.history || [];
    const [stTxt, stCls] = PROJ_STATUS_LABEL[p.status] || [p.status, ""];
    const updHtml = updates.length ? updates.map((u) => {
      const um = memberByIdOrName(u.author_user_id, u.author_name);
      return `<div class="arg-card"><div style="display:flex;justify-content:space-between;gap:6px;align-items:center;"><div><span class="badge ok">${esc(UPD_TYPE_LABEL[u.update_type] || u.update_type)}</span> <strong>${esc(u.title)}</strong> <span class="badge">v${u.revision_no}</span></div><span class="badge">${u.progress_pct_snapshot}%</span></div><div style="font-size:13px;margin:6px 0;">${esc(u.content)}</div><div style="display:flex;justify-content:space-between;align-items:center;font-size:11px;" class="muted"><span style="display:inline-flex;align-items:center;gap:5px;">${renderAvatarHtml(um?.avatar, u.author_name, um?.gender, "avatar-xs")}${esc(u.author_name)} · 更新于 ${esc(u.updated_at.slice(0, 19).replace("T", " "))}</span>${u.can_edit ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.openProjectUpdateModal(${u.id})" type="button">修改提交内容</button>` : `<span>（他人提交只读）</span>`}</div></div>`;
    }).join("") : `<div class="muted">暂无进展记录</div>`;
    const revHtml = reviews.length ? reviews.map((r) => {
      const [satTxt, satCls] = SAT_LABEL[r.satisfaction] || [r.satisfaction, ""];
      const [stanceTxt, stanceCls] = STANCE_LABEL[r.stance] || [r.stance, ""];
      const resTarget = r.stance === "reserve" && r.reservation_target ? `<span class="badge warn">保留针对：${esc(RES_TARGET_LABEL[r.reservation_target] || r.reservation_target)}</span>` : "";
      const rm = memberByIdOrName(r.reviewer_user_id, r.reviewer_name);
      return `<div class="arg-card"><div style="display:flex;justify-content:space-between;gap:6px;flex-wrap:wrap;align-items:center;"><div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center;">${renderAvatarHtml(rm?.avatar, r.reviewer_name, rm?.gender, "avatar-xs")}<strong>复核人：${esc(r.reviewer_name)}</strong><span class="badge ${satCls}">满意度：${satTxt}</span><span class="badge ${stanceCls}">立场：${stanceTxt}</span>${resTarget}<span class="badge">v${r.revision_no}</span></div><span class="muted" style="font-size:11px;">核查进度 ${r.progress_pct_at_review}%</span></div><div style="font-size:13px;margin:8px 0 4px;"><strong>客观依据：</strong>${esc(r.evidence_basis)}</div>${r.comment ? `<div style="font-size:12px;" class="muted"><strong>补充意见：</strong>${esc(r.comment)}</div>` : ""}${r.can_edit ? `<div style="text-align:right;margin-top:4px;"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.openProjectReviewModal(${r.id})" type="button">修订复核意见</button></div>` : ""}</div>`;
    }).join("") : `<div class="muted">暂未提交复核结论</div>`;
    const histHtml = history.length ? history.map((h) => `<div class="step-box" style="margin-bottom:6px;"><div style="display:flex;justify-content:space-between;gap:8px;font-size:12px;"><div><span class="badge">${esc(h.action)}</span> <strong>${esc(h.summary)}</strong></div><span class="muted">${esc(h.created_at.slice(0, 19).replace("T", " "))}</span></div><div class="muted" style="font-size:11px;margin-top:3px;">操作人：${esc(h.actor_name)} · Hash: <code>${esc(h.entry_hash.slice(0, 16))}...</code></div>${h.before_json ? `<div style="font-size:11px;margin-top:4px;color:var(--gold);"><strong>改前：</strong><code>${esc(h.before_json)}</code></div>` : ""}${h.after_json ? `<div style="font-size:11px;margin-top:2px;color:var(--green);"><strong>改后：</strong><code>${esc(h.after_json)}</code></div>` : ""}</div>`).join("") : `<div class="muted">暂无历史记录</div>`;
    const om = memberByIdOrName(p.owner_user_id, p.owner_name);
    const rvm = memberByIdOrName(p.reviewer_user_id, p.reviewer_name);
    $("project-detail-pane").innerHTML = `
      <div class="card"><div class="card-header"><div><h3 style="margin:0;">${esc(p.title)}</h3><div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;align-items:center;"><span class="badge ok" style="display:inline-flex;align-items:center;gap:4px;">${renderAvatarHtml(om?.avatar, p.owner_name, om?.gender, "avatar-xs")}负责人：${esc(p.owner_name)}</span><span class="badge warn" style="display:inline-flex;align-items:center;gap:4px;">${p.reviewer_name ? renderAvatarHtml(rvm?.avatar, p.reviewer_name, rvm?.gender, "avatar-xs") : ""}复核人：${esc(p.reviewer_name || "任意成员(未专人锁定)")}</span><span class="badge">${esc(p.category)} · ${esc(p.target_date || "未设")}</span></div></div><div class="btn-group"><span class="badge ${stCls}">${stTxt} (${p.progress_pct}%)</span><button class="btn btn-secondary btn-sm" onclick="window.__homeos.openProjectModal(true)" type="button">编辑分工与进度</button></div></div><div class="progress-track"><div class="progress-fill" style="width:${Math.min(100, p.progress_pct)}%"></div></div><div style="font-size:13px;margin-top:6px;">${esc(p.description || "暂无详细说明")}</div></div>
      <div class="card"><div class="card-header"><h3>复核人评价、依据与立场</h3>${res.can_review ? `<button class="btn btn-primary btn-sm" onclick="window.__homeos.openProjectReviewModal(null)" type="button">+ 提交复核意见</button>` : `<span class="badge">仅指定复核人(${esc(p.reviewer_name)})可提交</span>`}</div>${revHtml}</div>
      <div class="card"><div class="card-header"><h3>项目进展与提交内容（本人条目可修订）</h3><button class="btn btn-primary btn-sm" onclick="window.__homeos.openProjectUpdateModal(null)" type="button">+ 追加进展</button></div>${updHtml}</div>
      <div class="card"><div class="card-header"><h3>本项目不可篡改历史记录</h3><span class="badge ok">SHA-256 哈希链保护</span></div>${histHtml}</div>
    `;
  }

  function openProjectModal(isEdit = false) {
    const existing = isEdit ? state.activeProjectDetail?.project : null;
    const memberOpts = (sid) => `<option value="">-- 手动填写 --</option>` + (state.familyMembers || []).map((m) => `<option value="${m.id}" ${Number(sid) === m.id ? "selected" : ""}>${esc(m.display_name)} (${esc(m.username)})</option>`).join("");
    openModal(existing ? "修改项目分工与进度" : "新建家庭项目（区分负责人与复核人）",
      `<div class="field-row"><label>项目名称</label><input id="m-pj-title" required value="${esc(existing?.title || "")}" /></div>
       <div class="field-row"><label>类别</label><input id="m-pj-cat" required value="${esc(existing?.category || "居家建设")}" /></div>
       <div class="field-row"><label>状态</label><select id="m-pj-st">${Object.entries(PROJ_STATUS_LABEL).map(([k, [v]]) => `<option value="${k}" ${existing?.status === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>当前进度(%)</label><input id="m-pj-pct" type="number" min="0" max="100" required value="${existing?.progress_pct ?? 0}" /></div>
       <div class="field-row"><label>负责人账号</label><select id="m-pj-owner-id">${memberOpts(existing?.owner_user_id)}</select></div>
       <div class="field-row"><label>负责人名称</label><input id="m-pj-owner" value="${esc(existing?.owner_name || state.user.display_name)}" /></div>
       <div class="field-row"><label>复核人账号</label><select id="m-pj-rev-id">${memberOpts(existing?.reviewer_user_id)}</select></div>
       <div class="field-row"><label>复核人名称</label><input id="m-pj-rev" value="${esc(existing?.reviewer_name || "")}" /></div>
       <div class="field-row"><label>目标日期</label><input id="m-pj-date" type="date" value="${esc(existing?.target_date || "")}" /></div>
       <div class="field-row"><label>项目说明</label><textarea id="m-pj-desc" rows="3">${esc(existing?.description || "")}</textarea></div>`,
      async () => {
        const p = {
          title: $("m-pj-title").value.trim(), category: $("m-pj-cat").value.trim(), status: $("m-pj-st").value,
          progress_pct: Number($("m-pj-pct").value || 0),
          owner_user_id: $("m-pj-owner-id").value ? Number($("m-pj-owner-id").value) : null, owner_name: $("m-pj-owner").value.trim(),
          reviewer_user_id: $("m-pj-rev-id").value ? Number($("m-pj-rev-id").value) : null, reviewer_name: $("m-pj-rev").value.trim(),
          target_date: $("m-pj-date").value, description: $("m-pj-desc").value.trim(),
        };
        if (existing) { await api(`/api/projects/${existing.id}`, { method: "PUT", body: JSON.stringify(p) }); showToast("项目已更新"); }
        else { const r = await api("/api/projects", { method: "POST", body: JSON.stringify(p) }); state.activeProjectId = r.id; showToast("项目已创建"); }
        await renderProjectsTab();
      });
    $("m-pj-owner-id").onchange = () => { const m = (state.familyMembers || []).find((x) => x.id === Number($("m-pj-owner-id").value)); if (m) $("m-pj-owner").value = m.display_name; };
    $("m-pj-rev-id").onchange = () => { const m = (state.familyMembers || []).find((x) => x.id === Number($("m-pj-rev-id").value)); if (m) $("m-pj-rev").value = m.display_name; };
  }

  function openProjectReviewModal(reviewId = null) {
    const existing = reviewId ? (state.activeProjectDetail?.reviews || []).find((r) => r.id === reviewId) : null;
    const curPct = state.activeProjectDetail?.project?.progress_pct ?? 0;
    const curStance = existing?.stance || "approve";
    openModal(existing ? "修订复核意见（改前永久保留）" : "提交项目复核意见",
      `<div class="field-row"><label>核查进度(%)</label><input id="m-pr-pct" type="number" min="0" max="100" required value="${existing ? existing.progress_pct_at_review : curPct}" /></div>
       <div class="field-row"><label>复核满意度</label><select id="m-pr-sat">${Object.entries(SAT_LABEL).map(([k, [v]]) => `<option value="${k}" ${existing?.satisfaction === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>复核立场</label><select id="m-pr-stance">${Object.entries(STANCE_LABEL).map(([k, [v]]) => `<option value="${k}" ${curStance === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row ${curStance === "reserve" ? "" : "hidden"}" id="m-pr-res-row"><label>保留针对维度</label><select id="m-pr-target"><option value="result_progress" ${existing?.reservation_target === "result_progress" ? "selected" : ""}>针对实际效果 / 当前进度</option><option value="plan_approach" ${existing?.reservation_target === "plan_approach" ? "selected" : ""}>针对推进计划 / 实施思路</option><option value="both" ${existing?.reservation_target === "both" ? "selected" : ""}>效果进度与计划思路均有保留</option></select></div>
       <div class="field-row"><label>客观依据(必填)</label><textarea id="m-pr-basis" rows="3" required>${esc(existing?.evidence_basis || "")}</textarea></div>
       <div class="field-row"><label>补充意见</label><textarea id="m-pr-comment" rows="3">${esc(existing?.comment || "")}</textarea></div>`,
      async () => {
        const stance = $("m-pr-stance").value;
        const p = { progress_pct_at_review: Number($("m-pr-pct").value || 0), satisfaction: $("m-pr-sat").value, stance, reservation_target: stance === "reserve" ? $("m-pr-target").value : "", evidence_basis: $("m-pr-basis").value.trim(), comment: $("m-pr-comment").value.trim() };
        if (existing) { await api(`/api/projects/${state.activeProjectId}/reviews/${existing.id}`, { method: "PUT", body: JSON.stringify(p) }); showToast("复核意见已修订"); }
        else { await api(`/api/projects/${state.activeProjectId}/reviews`, { method: "POST", body: JSON.stringify(p) }); showToast("复核意见已提交"); }
        await renderProjectsTab();
      });
    $("m-pr-stance").onchange = () => { $("m-pr-res-row").classList.toggle("hidden", $("m-pr-stance").value !== "reserve"); };
  }

  function openProjectUpdateModal(updId = null) {
    const existing = updId ? (state.activeProjectDetail?.updates || []).find((u) => u.id === updId) : null;
    const curPct = state.activeProjectDetail?.project?.progress_pct ?? 0;
    openModal(existing ? "修改已提交进展（原版永久留痕）" : "追加项目进展",
      `<div class="field-row"><label>进展类型</label><select id="m-pu-type">${Object.entries(UPD_TYPE_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.update_type === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>更新后进度(%)</label><input id="m-pu-pct" type="number" min="0" max="100" required value="${existing ? existing.progress_pct_snapshot : curPct}" /></div>
       <div class="field-row"><label>进展标题</label><input id="m-pu-title" required value="${esc(existing?.title || "")}" placeholder="一句话概括本阶段进展" /></div>
       <div class="field-row"><label>详细说明</label><textarea id="m-pu-content" rows="4" required placeholder="记录完成情况、金额花费或下一步安排">${esc(existing?.content || "")}</textarea></div>`,
      async () => {
        const p = {
          update_type: $("m-pu-type").value,
          progress_pct_snapshot: Number($("m-pu-pct").value || 0),
          title: $("m-pu-title").value.trim(),
          content: $("m-pu-content").value.trim(),
        };
        if (existing) {
          await api(`/api/projects/${state.activeProjectId}/updates/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
          showToast("进展内容已修改，改前快照已永久保留");
        } else {
          await api(`/api/projects/${state.activeProjectId}/updates`, { method: "POST", body: JSON.stringify(p) });
          showToast("已追加项目进展");
        }
        await renderProjectsTab();
      });
  }

  async function renderHistoryTab() {
    const p = new URLSearchParams();
    if ($("hist-filter-type").value) p.set("entity_type", $("hist-filter-type").value);
    if ($("hist-filter-q").value.trim()) p.set("q", $("hist-filter-q").value.trim());
    const res = await api(`/api/history?${p.toString()}`);
    const items = res.items || [];
    $("history-list").innerHTML = items.length
      ? items
          .map(
            (h) => `<div class="card">
              <div style="display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap;">
                <div>
                  <span class="badge">${esc(h.entity_type)} #${h.entity_id}</span>
                  <span class="badge ok">${esc(h.action)}</span>
                  <strong>${esc(h.summary)}</strong>
                </div>
                <span class="muted" style="font-size:12px;">${esc(h.created_at.slice(0, 19).replace("T", " "))}</span>
              </div>
              <div class="muted" style="font-size:11px;margin-top:6px;">
                操作人：${esc(h.actor_name)} (${esc(SIDE_LABEL[h.actor_side] || h.actor_side)}) · Prev: <code>${esc(h.prev_hash.slice(0, 12))}</code> → Hash: <code>${esc(h.entry_hash.slice(0, 16))}</code>
              </div>
              ${h.before_json ? `<div style="font-size:11px;margin-top:6px;color:var(--gold);"><strong>变更前：</strong><code>${esc(h.before_json)}</code></div>` : ""}
              ${h.after_json ? `<div style="font-size:11px;margin-top:2px;color:var(--green);"><strong>变更后：</strong><code>${esc(h.after_json)}</code></div>` : ""}
            </div>`
          )
          .join("")
      : `<div class="card muted">暂无不可篡改历史记录。</div>`;
  }

  async function renderDecisionsTab() {
    const [dRes, rRes] = await Promise.all([api("/api/decisions"), api("/api/resources")]);
    state.decisions = dRes.items || []; state.resources = rRes.items || [];
    const stL = { pending: "待决策", approved: "已通过", rejected: "已否决", archived: "已归档" };
    $("decisions-grid").innerHTML = state.decisions.length ? state.decisions.map((d) => `<div class="card"><div class="card-header"><strong>${esc(d.title)}</strong><span class="badge">${stL[d.status] || d.status}</span></div><div><span class="badge">加权分 ${d.weighted_score}</span> <span class="badge">${esc(d.category)}</span></div><div style="font-size:12px;margin:6px 0;">结论：${esc(d.conclusion || "-")}</div><div class="btn-group"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editDecision(${d.id})" type="button">编辑</button><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteDecision(${d.id})" type="button">删除</button></div></div>`).join("") : `<div class="card muted">暂无决策事项</div>`;
    $("resources-tbody").innerHTML = state.resources.length ? state.resources.map((r) => `<tr><td><strong>${esc(r.name)}</strong></td><td>${esc(r.resource_type)}</td><td>${esc(r.owner_label)}</td><td class="num">¥${fmtCents(r.valuation_cents)}</td><td class="num">¥${fmtCents(r.renewal_cost_cents)}</td><td>${r.expires_on ? (r.expiring_soon ? `<span class="badge warn">${esc(r.expires_on)} (${r.days_until_expiry}天)</span>` : esc(r.expires_on)) : "-"}</td><td>${esc(r.location_hint || "-")}</td><td><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editResource(${r.id})" type="button">编辑</button> <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteResource(${r.id})" type="button">删除</button></td></tr>`).join("") : `<tr><td colspan="8" class="muted">暂无资源记录</td></tr>`;
  }

  async function renderSettings() {
    const [res, fam, llmRes] = await Promise.all([api("/api/settings"), api("/api/family/members"), api("/api/llm/profiles")]);
    state.settings = res.settings || {};
    state.familyMembers = fam.members || [];
    state.llmProfiles = llmRes.items || [];
    $("set-family-name").value = state.settings.family_name || "家庭财富与决策中心";
    $("set-usd-cny").value = state.settings.fx_usd_cny || "7.20";
    $("set-hkd-cny").value = state.settings.fx_hkd_cny || "0.92";
    const activeP = state.llmProfiles.find((p) => p.is_default);
    $("active-llm-badge").textContent = activeP ? `默认：${activeP.name} (${activeP.model_name})` : res.ai_api_key_configured ? `兼容配置 (${state.settings.ai_model || "AI"})` : "未启用外接LLM(走内置引擎)";
    $("llm-profiles-box").innerHTML = state.llmProfiles.length ? state.llmProfiles.map((p) => `<div class="arg-card" style="${p.is_default ? "border-color:var(--accent);" : ""}"><div style="display:flex;justify-content:space-between;gap:6px;flex-wrap:wrap;"><div><strong>${esc(p.name)}</strong> <span class="badge">${esc(PROVIDER_LABEL[p.provider] || p.provider)}</span> <span class="badge">${esc(p.model_name)}</span> ${p.is_default ? `<span class="badge ok">当前默认</span>` : ""}</div><span class="muted" style="font-size:11px;">Key: ${p.api_key_configured ? esc(p.api_key_hint) : "未填"}</span></div><div class="muted" style="font-size:11px;margin:4px 0;">${esc(p.base_url)}</div><div class="btn-group">${p.is_default ? "" : `<button class="btn btn-primary btn-sm" onclick="window.__homeos.activateLlmProfile(${p.id})" type="button">设为默认</button>`}<button class="btn btn-secondary btn-sm" onclick="window.__homeos.testLlmProfile(${p.id})" type="button">测试连通</button><button class="btn btn-ghost btn-sm" onclick="window.__homeos.openLlmProfileModal(${p.id})" type="button">编辑</button><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteLlmProfile(${p.id})" type="button">删除</button></div></div>`).join("") : `<div class="muted" style="font-size:13px;">点击右上角「+ 添加大模型」即可录入多套模型随时切换。</div>`;
    $("family-invite-badge").textContent = fam.invite_code ? `邀请码：${fam.invite_code}` : "普通成员";
    const rows = state.familyMembers.map((m) => `<tr><td><div style="display:flex;align-items:center;gap:8px;">${renderAvatarHtml(m.avatar, m.display_name, m.gender, "avatar-sm")}<div><strong>${esc(m.display_name)}</strong><div>${renderGenderBadge(m.gender)}</div></div></div></td><td><code>${esc(m.username)}</code></td><td><span class="badge">${esc(SIDE_LABEL[m.party_side] || m.party_side)}</span></td><td>${m.is_admin ? "管理员" : "成员"}</td><td>${state.user.is_admin || m.username === state.user.username ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.openEditMemberModal(${m.id})" type="button">编辑头像/资料</button>` : ""}</td></tr>`).join("");
    $("family-members-box").innerHTML = `<div class="table-wrap"><table class="data-table"><thead><tr><th>成员 / 性别</th><th>账号</th><th>争议方</th><th>角色</th><th>操作</th></tr></thead><tbody>${rows}</tbody></table></div>${state.user.is_admin ? `<div class="btn-group"><button class="btn btn-primary btn-sm" onclick="window.__homeos.openCreateMemberModal()" type="button">+ 直接为伴侣开账号</button><button class="btn btn-secondary btn-sm" onclick="window.__homeos.rotateInviteCode()" type="button">刷新邀请码</button></div>` : ""}`;
  }

  function openLlmProfileModal(profileId = null) {
    const existing = profileId ? (state.llmProfiles || []).find((p) => p.id === profileId) : null;
    openModal(existing ? "编辑大模型配置" : "添加大模型配置",
      `${existing ? "" : `<div class="field-row"><label>快捷预设</label><select id="m-llm-preset"><option value="">-- 选择常用模型一键填充 --</option>${Object.entries(LLM_PRESETS).map(([k, v]) => `<option value="${k}">${esc(v.name)} (${esc(v.model_name)})</option>`).join("")}</select></div>`}
       <div class="field-row"><label>显示名称</label><input id="m-llm-name" required value="${esc(existing?.name || "")}" /></div>
       <div class="field-row"><label>协议类型</label><select id="m-llm-provider">${Object.entries(PROVIDER_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.provider === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>API Base URL</label><input id="m-llm-url" type="url" required value="${esc(existing?.base_url || "https://api.openai.com/v1")}" /></div>
       <div class="field-row"><label>模型 ID</label><input id="m-llm-model" required value="${esc(existing?.model_name || "gpt-4o-mini")}" /></div>
       <div class="field-row"><label>API Key</label><input id="m-llm-key" type="password" ${existing ? "" : "required"} placeholder="${existing ? "留空保持不变" : "API Key"}" /></div>
       <div class="field-row"><label>设为默认</label><select id="m-llm-def"><option value="true" ${existing?.is_default ? "selected" : ""}>是</option><option value="false" ${!existing?.is_default ? "selected" : ""}>否</option></select></div>`,
      async () => {
        const p = { name: $("m-llm-name").value.trim(), provider: $("m-llm-provider").value, base_url: $("m-llm-url").value.trim(), model_name: $("m-llm-model").value.trim(), api_key: $("m-llm-key").value.trim() || null, temperature: 0.2, is_default: $("m-llm-def").value === "true" };
        if (existing) { await api(`/api/llm/profiles/${existing.id}`, { method: "PUT", body: JSON.stringify(p) }); showToast("已更新模型"); }
        else { await api("/api/llm/profiles", { method: "POST", body: JSON.stringify(p) }); showToast("已添加模型"); }
        await renderSettings();
      });
    if ($("m-llm-preset")) $("m-llm-preset").onchange = () => { const pre = LLM_PRESETS[$("m-llm-preset").value]; if (!pre) return; $("m-llm-name").value = pre.name; $("m-llm-provider").value = pre.provider; $("m-llm-url").value = pre.base_url; $("m-llm-model").value = pre.model_name; };
  }

  async function renderDiagnostics() {
    const [ver, health, status, logs] = await Promise.all([api("/api/version"), api("/healthz"), api("/api/status"), api("/api/logs")]);
    $("diag-status-pre").textContent = JSON.stringify({ healthz: health, version: ver, status }, null, 2);
    $("diag-logs-pre").textContent = (logs.logs || []).join("\n") || "(暂无日志)";
  }

  function openModal(title, html, onSubmit) {
    $("modal-title").textContent = title; $("modal-body").innerHTML = html; $("modal-error").classList.add("hidden");
    $("modal-form").onsubmit = async (ev) => { ev.preventDefault(); try { await onSubmit(); $("modal-dialog").close(); } catch (e) { $("modal-error").textContent = e.message; $("modal-error").classList.remove("hidden"); } };
    $("modal-dialog").showModal();
  }

  function openAccountModal(existing = null) {
    openModal(existing ? "编辑账户" : "新增账户",
      `<div class="field-row"><label>名称</label><input id="m-acc-name" required value="${esc(existing?.name || "")}" /></div>
       <div class="field-row"><label>类型</label><select id="m-acc-type">${Object.entries(ACCOUNT_TYPE_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.account_type === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>币种</label><select id="m-acc-cur">${["CNY","USD","HKD"].map((c) => `<option value="${c}" ${existing?.currency === c ? "selected" : ""}>${c}</option>`).join("")}</select></div>
       <div class="field-row"><label>余额(元)</label><input id="m-acc-bal" type="number" step="0.01" required value="${existing ? (existing.balance_cents / 100).toFixed(2) : "0.00"}" /></div>
       <div class="field-row"><label>机构</label><input id="m-acc-inst" value="${esc(existing?.institution || "")}" /></div>`,
      async () => {
        const p = { name: $("m-acc-name").value.trim(), account_type: $("m-acc-type").value, currency: $("m-acc-cur").value, balance_cents: Math.round(Number($("m-acc-bal").value) * 100), institution: $("m-acc-inst").value.trim(), note: "" };
        await api(existing ? `/api/finance/accounts/${existing.id}` : "/api/finance/accounts", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
        await renderFinance();
      });
  }

  function openTxModal() {
    if (!state.accounts.length) { showToast("请先新增账户", true); return; }
    const opts = state.accounts.map((a) => `<option value="${a.id}">${esc(a.name)}</option>`).join("");
    openModal("记一笔",
      `<div class="field-row"><label>类型</label><select id="m-tx-type"><option value="expense">支出</option><option value="income">收入</option><option value="transfer">转账</option></select></div>
       <div class="field-row"><label>账户</label><select id="m-tx-acc">${opts}</select></div>
       <div class="field-row hidden" id="m-tx-to-row"><label>转入账户</label><select id="m-tx-to">${opts}</select></div>
       <div class="field-row"><label>分类</label><input id="m-tx-cat" required value="餐饮买菜" /></div>
       <div class="field-row"><label>金额(元)</label><input id="m-tx-amt" type="number" step="0.01" min="0.01" required /></div>
       <div class="field-row"><label>日期</label><input id="m-tx-date" type="date" required value="${todayStr()}" /></div>`,
      async () => {
        const t = $("m-tx-type").value;
        await api("/api/finance/transactions", { method: "POST", body: JSON.stringify({ account_id: Number($("m-tx-acc").value), transfer_to_account_id: t === "transfer" ? Number($("m-tx-to").value) : null, tx_type: t, category: $("m-tx-cat").value.trim(), amount_cents: Math.round(Number($("m-tx-amt").value) * 100), occurred_on: $("m-tx-date").value, merchant: "", note: "" }) });
        await renderFinance();
      });
    $("m-tx-type").onchange = () => $("m-tx-to-row").classList.toggle("hidden", $("m-tx-type").value !== "transfer");
  }

  function openBudgetModal() {
    openModal("设置预算", `<div class="field-row"><label>月份</label><input id="m-bg-m" type="month" required value="${$("budget-month").value || monthStr()}" /></div><div class="field-row"><label>分类</label><input id="m-bg-c" required /></div><div class="field-row"><label>限额(元)</label><input id="m-bg-l" type="number" min="1" required value="3000" /></div>`, async () => { await api("/api/finance/budgets", { method: "POST", body: JSON.stringify({ month: $("m-bg-m").value, category: $("m-bg-c").value.trim(), limit_cents: Math.round(Number($("m-bg-l").value) * 100), note: "" }) }); await loadBudgets(); });
  }

  function openHoldingModal(existing = null) {
    openModal(existing ? "编辑持仓" : "新增持仓", `<div class="field-row"><label>代码</label><input id="m-h-sym" required value="${esc(existing?.symbol || "")}" /></div><div class="field-row"><label>名称</label><input id="m-h-name" required value="${esc(existing?.name || "")}" /></div><div class="field-row"><label>大类</label><select id="m-h-cls">${Object.entries(CLASS_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.asset_class === k ? "selected" : ""}>${v}</option>`).join("")}</select></div><div class="field-row"><label>市场</label><input id="m-h-mkt" value="${esc(existing?.market || "A-SHARE")}" /></div><div class="field-row"><label>币种</label><select id="m-h-cur">${["CNY","USD","HKD"].map((c) => `<option value="${c}" ${existing?.currency === c ? "selected" : ""}>${c}</option>`).join("")}</select></div><div class="field-row"><label>数量</label><input id="m-h-qty" type="number" step="0.0001" required value="${existing?.quantity ?? 0}" /></div><div class="field-row"><label>均价</label><input id="m-h-avg" type="number" step="0.0001" required value="${existing?.avg_cost ?? 0}" /></div><div class="field-row"><label>现价</label><input id="m-h-curp" type="number" step="0.0001" required value="${existing?.current_price ?? 0}" /></div>`, async () => {
      const p = { symbol: $("m-h-sym").value.trim(), name: $("m-h-name").value.trim(), asset_class: $("m-h-cls").value, market: $("m-h-mkt").value.trim(), currency: $("m-h-cur").value, quantity: Number($("m-h-qty").value), avg_cost: Number($("m-h-avg").value), current_price: Number($("m-h-curp").value), note: "" };
      await api(existing ? `/api/invest/holdings/${existing.id}` : "/api/invest/holdings", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
      await renderInvest();
    });
  }

  function openTradeModal() {
    if (!state.holdings.length) { showToast("请先新增持仓标的", true); return; }
    const opts = state.holdings.map((h) => `<option value="${h.id}">${esc(h.symbol)} ${esc(h.name)}</option>`).join("");
    openModal("记录交易", `<div class="field-row"><label>标的</label><select id="m-tr-h">${opts}</select></div><div class="field-row"><label>方向</label><select id="m-tr-side"><option value="buy">买入</option><option value="sell">卖出</option><option value="dividend">分红</option></select></div><div class="field-row"><label>数量</label><input id="m-tr-qty" type="number" step="0.0001" required value="100" /></div><div class="field-row"><label>价格</label><input id="m-tr-price" type="number" step="0.0001" required /></div><div class="field-row"><label>费用</label><input id="m-tr-fee" type="number" step="0.01" value="0" /></div><div class="field-row"><label>日期</label><input id="m-tr-date" type="date" required value="${todayStr()}" /></div>`, async () => {
      await api("/api/invest/trades", { method: "POST", body: JSON.stringify({ holding_id: Number($("m-tr-h").value), side: $("m-tr-side").value, quantity: Number($("m-tr-qty").value), price: Number($("m-tr-price").value), fee: Number($("m-tr-fee").value), traded_on: $("m-tr-date").value, note: "" }) });
      await renderInvest();
    });
  }

  function openDisputeModal(existing = null) {
    openModal(existing ? "编辑争议" : "发起新争议",
      `<div class="field-row"><label>主题</label><input id="m-dp-t" required value="${esc(existing?.title || "")}" /></div>
       <div class="field-row"><label>分类</label><input id="m-dp-c" required value="${esc(existing?.category || "财务规则")}" /></div>
       <div class="field-row"><label>状态</label><select id="m-dp-s">${[["open","待裁决"],["ruled","已裁决"],["resolved","已解决"],["archived","已归档"]].map(([k,v]) => `<option value="${k}" ${existing?.status === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>甲方称呼</label><input id="m-dp-a" required value="${esc(existing?.side_a_label || "甲方")}" /></div>
       <div class="field-row"><label>乙方称呼</label><input id="m-dp-b" required value="${esc(existing?.side_b_label || "乙方")}" /></div>
       <div class="field-row"><label>双盲冷静期</label><label style="display:flex;align-items:center;gap:6px;font-weight:normal;"><input id="m-dp-blind" type="checkbox" ${existing ? (existing.blind_mode ? "checked" : "") : "checked"} /> 开启双盲陈述（各自写完点击亮牌前互不可见）</label></div>
       <div class="field-row"><label>背景</label><textarea id="m-dp-sum" rows="3">${esc(existing?.summary || "")}</textarea></div>
       <div class="field-row"><label>预设边界</label><textarea id="m-dp-rules" rows="3">${esc(existing?.boundary_rules || "")}</textarea></div>`,
      async () => {
        const p = { title: $("m-dp-t").value.trim(), category: $("m-dp-c").value.trim(), status: $("m-dp-s").value, side_a_label: $("m-dp-a").value.trim(), side_b_label: $("m-dp-b").value.trim(), blind_mode: $("m-dp-blind").checked, summary: $("m-dp-sum").value.trim(), boundary_rules: $("m-dp-rules").value.trim() };
        if (existing) await api(`/api/disputes/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
        else { const r = await api("/api/disputes", { method: "POST", body: JSON.stringify(p) }); state.activeDisputeId = r.id; }
        await renderDisputesTab();
      });
  }

  function openArgModal(existing = null) {
    if (state.activeDisputeDetail?.dispute?.is_sealed) { showToast("该争议已签字翻篇封存，禁止继续追加或修改旧论点", true); return; }
    const canChoose = state.user.party_side === "member" && !existing;
    const existingRefs = existing?.refs || [];
    let refCandidates = [];
    openModal(existing ? "修改道理" : "添加我的道理",
      `${canChoose ? `<div class="field-row"><label>所属方</label><select id="m-arg-side"><option value="side_a">甲方</option><option value="side_b">乙方</option></select></div>` : `<div class="notice" style="font-size:12px;">当前账号归属【${esc(SIDE_LABEL[state.user.party_side] || state.user.party_side)}】</div>`}
       <div class="field-row"><label>类型</label><select id="m-arg-type">${Object.entries(ARG_TYPE_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.arg_type === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>标题</label><input id="m-arg-t" required value="${esc(existing?.title || "")}" /></div>
       <div class="field-row"><label>表达模板</label><div class="template-bar"><button type="button" class="btn btn-ghost btn-sm" id="tpl-fact-btn">+ 客观事实</button><button type="button" class="btn btn-ghost btn-sm" id="tpl-feel-btn">+ 感受与底线</button><button type="button" class="btn btn-ghost btn-sm" id="tpl-rule-btn">+ 期望规则</button></div></div>
       <div class="field-row"><label>具体依据</label><textarea id="m-arg-c" rows="4" required>${esc(existing?.content || "")}</textarea></div>
       <div class="field-row"><label>引用站内证据</label><div id="m-arg-refs-box" class="ref-picker-box"><span class="muted" style="font-size:12px;">正在加载可引用账单/项目/契约...</span></div></div>
       <div class="field-row"><label>重要度</label><input id="m-arg-w" type="number" min="1" max="5" value="${existing?.weight_claim ?? 4}" /></div>`,
      async () => {
        const checkedRefs = Array.from(document.querySelectorAll("#m-arg-refs-box input[type=checkbox]:checked")).map((cb) => refCandidates[Number(cb.dataset.idx)]).filter(Boolean);
        const p = { party_side: canChoose ? $("m-arg-side").value : null, arg_type: $("m-arg-type").value, title: $("m-arg-t").value.trim(), content: $("m-arg-c").value.trim(), weight_claim: Number($("m-arg-w").value || 3), refs: checkedRefs };
        await api(existing ? `/api/disputes/${state.activeDisputeId}/arguments/${existing.id}` : `/api/disputes/${state.activeDisputeId}/arguments`, { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
        await renderDisputesTab();
      });
    const appendTpl = (txt) => { const el = $("m-arg-c"); if (!el) return; el.value = el.value.trim() ? `${el.value.trim()}\n${txt}` : txt; el.focus(); };
    if ($("tpl-fact-btn")) $("tpl-fact-btn").onclick = () => appendTpl("【客观事实】时间/金额/原委：");
    if ($("tpl-feel-btn")) $("tpl-feel-btn").onclick = () => appendTpl("【感受与底线】我的感受与不可退让的底线：");
    if ($("tpl-rule-btn")) $("tpl-rule-btn").onclick = () => appendTpl("【期望规则】我希望今后同类情况双方按此执行：");
    api(`/api/disputes/ref-candidates?dispute_id=${state.activeDisputeId}`).then((cand) => {
      refCandidates = [...(cand.transactions || []), ...(cand.projects || []), ...(cand.contracts || []), ...(cand.arguments || [])];
      const box = $("m-arg-refs-box");
      if (!box) return;
      box.innerHTML = refCandidates.length
        ? refCandidates.map((r, idx) => `<label class="ref-picker-item"><input type="checkbox" data-idx="${idx}" ${existingRefs.some((er) => er.kind === r.kind && Number(er.ref_id) === Number(r.ref_id)) ? "checked" : ""} /><span>${esc(r.label)}</span></label>`).join("")
        : `<span class="muted" style="font-size:12px;">暂无可引用站内证据</span>`;
    }).catch(() => {});
  }

  function openReflectionModal() {
    openModal("补充事后进展与反思", `<div class="field-row"><label>类型</label><select id="m-rf-t">${Object.entries(REFL_TYPE_LABEL).map(([k, v]) => `<option value="${k}">${v}</option>`).join("")}</select></div><div class="field-row"><label>日期</label><input id="m-rf-d" type="date" required value="${todayStr()}" /></div><div class="field-row"><label>评分(1-5)</label><input id="m-rf-r" type="number" min="1" max="5" value="4" /></div><div class="field-row"><label>内容</label><textarea id="m-rf-c" rows="4" required></textarea></div>`, async () => {
      await api(`/api/disputes/${state.activeDisputeId}/reflections`, { method: "POST", body: JSON.stringify({ entry_type: $("m-rf-t").value, happened_on: $("m-rf-d").value, outcome_rating: Number($("m-rf-r").value), content: $("m-rf-c").value.trim() }) });
      await loadDisputeDetail(state.activeDisputeId);
    });
  }

  function openDecisionModal(existing = null) {
    openModal(existing ? "编辑决策" : "新建决策", `<div class="field-row"><label>主题</label><input id="m-d-t" required value="${esc(existing?.title || "")}" /></div><div class="field-row"><label>分类</label><input id="m-d-c" required value="${esc(existing?.category || "大额财务")}" /></div><div class="field-row"><label>状态</label><select id="m-d-s">${[["pending","待决策"],["approved","已通过"],["rejected","已否决"],["archived","已归档"]].map(([k,v]) => `<option value="${k}" ${existing?.status === k ? "selected" : ""}>${v}</option>`).join("")}</select></div><div class="field-row"><label>预算(元)</label><input id="m-d-cost" type="number" value="${existing ? (existing.estimated_cost_cents / 100).toFixed(0) : 0}" /></div><div class="field-row"><label>影响(1-10)</label><input id="m-d-imp" type="number" min="1" max="10" value="${existing?.score_impact ?? 7}" /></div><div class="field-row"><label>风险(1-10)</label><input id="m-d-rsk" type="number" min="1" max="10" value="${existing?.score_risk ?? 4}" /></div><div class="field-row"><label>紧迫(1-10)</label><input id="m-d-urg" type="number" min="1" max="10" value="${existing?.score_urgency ?? 6}" /></div><div class="field-row"><label>结论</label><input id="m-d-con" value="${esc(existing?.conclusion || "")}" /></div>`, async () => {
      const p = { title: $("m-d-t").value.trim(), category: $("m-d-c").value.trim(), status: $("m-d-s").value, estimated_cost_cents: Math.round(Number($("m-d-cost").value) * 100), score_impact: Number($("m-d-imp").value), score_risk: Number($("m-d-rsk").value), score_urgency: Number($("m-d-urg").value), pros: "", cons: "", conclusion: $("m-d-con").value.trim(), review_date: "" };
      await api(existing ? `/api/decisions/${existing.id}` : "/api/decisions", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
      await renderDecisionsTab();
    });
  }

  function openResourceModal(existing = null) {
    openModal(existing ? "编辑资源" : "登记资源", `<div class="field-row"><label>名称</label><input id="m-r-n" required value="${esc(existing?.name || "")}" /></div><div class="field-row"><label>类别</label><input id="m-r-t" required value="${esc(existing?.resource_type || "保单")}" /></div><div class="field-row"><label>归属</label><input id="m-r-o" value="${esc(existing?.owner_label || "家庭共有")}" /></div><div class="field-row"><label>估值(元)</label><input id="m-r-v" type="number" value="${existing ? (existing.valuation_cents / 100).toFixed(0) : 0}" /></div><div class="field-row"><label>续费(元)</label><input id="m-r-ren" type="number" value="${existing ? (existing.renewal_cost_cents / 100).toFixed(0) : 0}" /></div><div class="field-row"><label>到期日</label><input id="m-r-exp" type="date" value="${esc(existing?.expires_on || "")}" /></div><div class="field-row"><label>位置</label><input id="m-r-loc" value="${esc(existing?.location_hint || "")}" /></div>`, async () => {
      const p = { name: $("m-r-n").value.trim(), resource_type: $("m-r-t").value.trim(), owner_label: $("m-r-o").value.trim(), valuation_cents: Math.round(Number($("m-r-v").value) * 100), renewal_cost_cents: Math.round(Number($("m-r-ren").value) * 100), expires_on: $("m-r-exp").value, location_hint: $("m-r-loc").value.trim(), note: "" };
      await api(existing ? `/api/resources/${existing.id}` : "/api/resources", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
      await renderDecisionsTab();
    });
  }

  window.__homeos = {
    editAccount: (id) => openAccountModal(state.accounts.find((a) => a.id === id)),
    deleteAccount: async (id) => { try { await api(`/api/finance/accounts/${id}`, { method: "DELETE" }); await renderFinance(); } catch (e) { showToast(e.message, true); } },
    deleteTx: async (id) => { try { await api(`/api/finance/transactions/${id}`, { method: "DELETE" }); await renderFinance(); } catch (e) { showToast(e.message, true); } },
    deleteBudget: async (id) => { try { await api(`/api/finance/budgets/${id}`, { method: "DELETE" }); await loadBudgets(); } catch (e) { showToast(e.message, true); } },
    editHolding: (id) => openHoldingModal(state.holdings.find((h) => h.id === id)),
    deleteHolding: async (id) => { try { await api(`/api/invest/holdings/${id}`, { method: "DELETE" }); await renderInvest(); } catch (e) { showToast(e.message, true); } },
    deleteTrade: async (id) => { try { await api(`/api/invest/trades/${id}`, { method: "DELETE" }); await renderInvest(); } catch (e) { showToast(e.message, true); } },
    editDecision: (id) => openDecisionModal(state.decisions.find((d) => d.id === id)),
    deleteDecision: async (id) => { try { await api(`/api/decisions/${id}`, { method: "DELETE" }); await renderDecisionsTab(); } catch (e) { showToast(e.message, true); } },
    editResource: (id) => openResourceModal(state.resources.find((r) => r.id === id)),
    deleteResource: async (id) => { try { await api(`/api/resources/${id}`, { method: "DELETE" }); await renderDecisionsTab(); } catch (e) { showToast(e.message, true); } },
    selectDispute: (id) => { state.activeDisputeId = id; state.activeRulingIdx = 0; renderDisputesTab(); },
    editDispute: () => openDisputeModal(state.activeDisputeDetail?.dispute),
    deleteDispute: async (id) => { try { await api(`/api/disputes/${id}`, { method: "DELETE" }); state.activeDisputeId = null; await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    openArgModal,
    editArg: (argId) => openArgModal((state.activeDisputeDetail?.arguments || []).find((a) => a.id === argId)),
    deleteArg: async (argId) => { try { await api(`/api/disputes/${state.activeDisputeId}/arguments/${argId}`, { method: "DELETE" }); await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    openReflectionModal,
    selectProject: (id) => { state.activeProjectId = id; renderProjectsTab().catch((e) => showToast(e.message, true)); },
    openProjectModal,
    openProjectUpdateModal,
    openProjectReviewModal,
    openLlmProfileModal,
    activateLlmProfile: async (id) => { try { const r = await api(`/api/llm/profiles/${id}/activate`, { method: "POST" }); showToast(`已切换默认模型：${r.model_name}`); await renderSettings(); } catch (e) { showToast(e.message, true); } },
    testLlmProfile: async (id) => { try { showToast("测试连通性..."); const r = await api(`/api/llm/profiles/${id}/test`, { method: "POST" }); showToast(`成功 (${r.model_name}): ${r.reply}`); } catch (e) { showToast(e.message, true); } },
    deleteLlmProfile: async (id) => { try { await api(`/api/llm/profiles/${id}`, { method: "DELETE" }); showToast("已删除"); await renderSettings(); } catch (e) { showToast(e.message, true); } },
    deleteReflection: async (refId) => { try { await api(`/api/disputes/${state.activeDisputeId}/reflections/${refId}`, { method: "DELETE" }); await loadDisputeDetail(state.activeDisputeId); } catch (e) { showToast(e.message, true); } },
    markDisputeReady: async () => { try { const r = await api(`/api/disputes/${state.activeDisputeId}/ready`, { method: "POST" }); showToast(r.blind_unlocked ? "双方均已亮牌！" : "已标记亮牌"); await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    ackArgFact: async (argId, status) => { let note = ""; if (status === "disputed") { note = prompt("请简述异议原因：") || ""; if (!note.trim()) return; } try { await api(`/api/disputes/${state.activeDisputeId}/arguments/${argId}/ack`, { method: "POST", body: JSON.stringify({ status, note: note.trim() }) }); await loadDisputeDetail(state.activeDisputeId); } catch (e) { showToast(e.message, true); } },
    signDisputeClose: async () => { const contract_title = ($("close-contract-title")?.value || "").trim(), if_trigger = ($("close-if-trigger")?.value || "").trim(), then_rule = ($("close-then-rule")?.value || "").trim(); if (!if_trigger || !then_rule) { showToast("请填写完整契约条款", true); return; } try { const r = await api(`/api/disputes/${state.activeDisputeId}/close`, { method: "POST", body: JSON.stringify({ contract_title, if_trigger, then_rule }) }); showToast(r.is_sealed ? "已签字翻篇封存！" : "己方已签字"); await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    previewRefChip: (argId, refIdx) => { const refItem = (state.activeDisputeDetail?.arguments || []).find((a) => a.id === argId)?.refs?.[refIdx]; if (refItem) openModal("站内证据引用快照", `<div class="notice"><strong>${esc(refItem.label)}</strong></div><div style="font-size:13px;margin-top:8px;white-space:pre-wrap;">${esc(refItem.snapshot || "")}</div>`, async () => {}); },
    archiveContract: async (cid) => { if (confirm("确认归档废止？")) try { await api(`/api/contracts/${cid}/archive`, { method: "PUT" }); await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    runAdjudicate: async () => { try { const sel = $("ai-profile-select")?.value || "auto"; const payload = sel.startsWith("profile:") ? { engine: "llm", llm_profile_id: Number(sel.slice(8)) } : { engine: sel }; await api(`/api/disputes/${state.activeDisputeId}/adjudicate`, { method: "POST", body: JSON.stringify(payload) }); showToast("裁决书已生成"); await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    openCreateMemberModal: () => {
      let picker = null;
      openModal("开设伴侣独立账号", `<div class="field-row"><label>账号名</label><input id="m-mem-u" required minlength="2" /></div><div class="field-row"><label>称呼</label><input id="m-mem-d" required /></div><div class="field-row"><label>性别</label><select id="m-mem-g"><option value="female">女 (♀)</option><option value="male">男 (♂)</option><option value="other">其他</option><option value="unspecified">保密</option></select></div><div class="field-row"><label>专属头像</label><div id="m-mem-av" class="avatar-picker-wrap"></div></div><div class="field-row"><label>争议方</label><select id="m-mem-s"><option value="side_b">乙方</option><option value="side_a">甲方</option><option value="member">成员</option></select></div><div class="field-row"><label>密码</label><input id="m-mem-p" type="password" required minlength="6" /></div>`, async () => {
        await api("/api/family/members", { method: "POST", body: JSON.stringify({ username: $("m-mem-u").value.trim(), display_name: $("m-mem-d").value.trim(), gender: $("m-mem-g").value, avatar: picker ? picker.getValue() : null, party_side: $("m-mem-s").value, password: $("m-mem-p").value }) });
        showToast("账号已创建"); await renderSettings();
      });
      picker = mountAvatarPicker($("m-mem-av"), "preset:f_elegant", "female", $("m-mem-g"));
    },
    openProfileModal: () => {
      let picker = null;
      openModal("编辑个人资料、性别与头像", `<div class="field-row"><label>称呼</label><input id="m-pr-disp" required value="${esc(state.user.display_name)}" /></div><div class="field-row"><label>性别</label><select id="m-pr-g"><option value="male" ${state.user.gender === "male" ? "selected" : ""}>男 (♂)</option><option value="female" ${state.user.gender === "female" ? "selected" : ""}>女 (♀)</option><option value="other" ${state.user.gender === "other" ? "selected" : ""}>其他</option><option value="unspecified" ${state.user.gender === "unspecified" ? "selected" : ""}>保密</option></select></div><div class="field-row"><label>专属头像</label><div id="m-pr-av" class="avatar-picker-wrap"></div></div>`, async () => {
        const r = await api("/api/auth/profile", { method: "PUT", body: JSON.stringify({ display_name: $("m-pr-disp").value.trim(), gender: $("m-pr-g").value, avatar: picker ? picker.getValue() : state.user.avatar }) });
        showAuthGate(true, true, { ...r.user, family_name: $("sidebar-family-name").textContent });
        const fam = await api("/api/family/members").catch(() => ({ members: [] }));
        state.familyMembers = fam.members || [];
        showToast("个人资料与头像已更新"); await switchTab(state.tab);
      });
      picker = mountAvatarPicker($("m-pr-av"), state.user.avatar, state.user.gender, $("m-pr-g"));
    },
    openEditMemberModal: (mid) => {
      const m = (state.familyMembers || []).find((x) => x.id === Number(mid)); if (!m) return;
      let picker = null;
      openModal(`编辑成员资料：${m.display_name}`, `<div class="field-row"><label>称呼</label><input id="m-ed-disp" required value="${esc(m.display_name)}" /></div><div class="field-row"><label>性别</label><select id="m-ed-g"><option value="male" ${m.gender === "male" ? "selected" : ""}>男 (♂)</option><option value="female" ${m.gender === "female" ? "selected" : ""}>女 (♀)</option><option value="other" ${m.gender === "other" ? "selected" : ""}>其他</option><option value="unspecified" ${m.gender === "unspecified" ? "selected" : ""}>保密</option></select></div><div class="field-row"><label>争议方</label><select id="m-ed-s"><option value="side_a" ${m.party_side === "side_a" ? "selected" : ""}>甲方</option><option value="side_b" ${m.party_side === "side_b" ? "selected" : ""}>乙方</option><option value="member" ${m.party_side === "member" ? "selected" : ""}>成员</option></select></div><div class="field-row"><label>专属头像</label><div id="m-ed-av" class="avatar-picker-wrap"></div></div>`, async () => {
        const r = await api(`/api/family/members/${m.id}`, { method: "PUT", body: JSON.stringify({ display_name: $("m-ed-disp").value.trim(), gender: $("m-ed-g").value, party_side: $("m-ed-s").value, avatar: picker ? picker.getValue() : m.avatar }) });
        if (m.username === state.user.username) showAuthGate(true, true, { ...r.user, family_name: $("sidebar-family-name").textContent });
        showToast("成员资料已更新"); await renderSettings();
      });
      picker = mountAvatarPicker($("m-ed-av"), m.avatar, m.gender, $("m-ed-g"));
    },
    rotateInviteCode: async () => { try { const r = await api("/api/family/invite-code/rotate", { method: "POST" }); showToast(`新邀请码：${r.invite_code}`); await renderSettings(); } catch (e) { showToast(e.message, true); } },
  };

  function bindEvents() {
    $("auth-theme-btn").onclick = cycleTheme; $("theme-toggle-btn").onclick = cycleTheme;
    if ($("user-profile-pill")) $("user-profile-pill").onclick = () => window.__homeos.openProfileModal();
    setupAvatarPicker = mountAvatarPicker($("setup-avatar-picker"), "preset:m_gentleman", "male", $("setup-gender"));
    joinAvatarPicker = mountAvatarPicker($("join-avatar-picker"), "preset:f_elegant", "female", $("join-gender"));
    $("run-mode-select").onchange = () => { state.mode = $("run-mode-select").value; $("remote-url-row").classList.toggle("hidden", state.mode !== "remote"); if (state.mode === "local") refreshAuthStatus(); };
    $("remote-base-url").onchange = () => { state.remoteBase = $("remote-base-url").value.trim().replace(/\/+$/, ""); localStorage.setItem(REMOTE_CFG_KEY, JSON.stringify({ mode: state.mode, remoteBase: state.remoteBase })); if (state.mode === "remote" && state.remoteBase) refreshAuthStatus(); };

    document.querySelectorAll("#auth-mode-tabs .subtab").forEach((btn) => {
      btn.onclick = () => {
        const m = btn.dataset.authMode;
        document.querySelectorAll("#auth-mode-tabs .subtab").forEach((b) => b.classList.toggle("active", b === btn));
        $("login-form").classList.toggle("hidden", m !== "login");
        $("join-form").classList.toggle("hidden", m !== "join");
      };
    });

    $("setup-form").onsubmit = async (ev) => {
      ev.preventDefault(); $("setup-error").classList.add("hidden");
      if ($("setup-password").value !== $("setup-confirm").value) { $("setup-error").textContent = "两次密码不一致"; $("setup-error").classList.remove("hidden"); return; }
      try {
        if (state.mode === "remote") state.remoteBase = $("remote-base-url").value.trim().replace(/\/+$/, "");
        const res = await api("/api/auth/setup", { method: "POST", body: JSON.stringify({ family_name: $("setup-family-name").value.trim(), username: $("setup-username").value.trim(), display_name: $("setup-display-name").value.trim(), gender: $("setup-gender").value, avatar: setupAvatarPicker ? setupAvatarPicker.getValue() : null, password: $("setup-password").value }) });
        state.remoteToken = res.token || ""; showAuthGate(true, true, res); const fam = await api("/api/family/members").catch(() => ({ members: [] })); state.familyMembers = fam.members || []; showToast(`邀请码：${res.invite_code}`); await switchTab("overview");
      } catch (e) { $("setup-error").textContent = e.message; $("setup-error").classList.remove("hidden"); }
    };

    $("login-form").onsubmit = async (ev) => {
      ev.preventDefault(); $("login-error").classList.add("hidden");
      try {
        if (state.mode === "remote") state.remoteBase = $("remote-base-url").value.trim().replace(/\/+$/, "");
        const res = await api("/api/auth/login", { method: "POST", body: JSON.stringify({ username: $("login-username").value.trim(), password: $("login-password").value }) });
        $("login-password").value = ""; state.remoteToken = res.token || ""; showAuthGate(true, true, res); const fam = await api("/api/family/members").catch(() => ({ members: [] })); state.familyMembers = fam.members || []; await switchTab("overview");
      } catch (e) { $("login-error").textContent = e.message; $("login-error").classList.remove("hidden"); }
    };

    $("join-form").onsubmit = async (ev) => {
      ev.preventDefault(); $("join-error").classList.add("hidden");
      try {
        if (state.mode === "remote") state.remoteBase = $("remote-base-url").value.trim().replace(/\/+$/, "");
        const res = await api("/api/auth/join", { method: "POST", body: JSON.stringify({ invite_code: $("join-code").value.trim(), username: $("join-username").value.trim(), display_name: $("join-display").value.trim(), gender: $("join-gender").value, avatar: joinAvatarPicker ? joinAvatarPicker.getValue() : null, party_side: $("join-side").value, password: $("join-password").value }) });
        $("join-password").value = ""; state.remoteToken = res.token || ""; showAuthGate(true, true, res); const fam = await api("/api/family/members").catch(() => ({ members: [] })); state.familyMembers = fam.members || []; await switchTab("overview");
      } catch (e) { $("join-error").textContent = e.message; $("join-error").classList.remove("hidden"); }
    };

    $("logout-btn").onclick = async () => { await api("/api/auth/logout", { method: "POST" }).catch(() => {}); state.remoteToken = ""; refreshAuthStatus(); };
    document.querySelectorAll("#main-nav .nav-item").forEach((b) => (b.onclick = () => switchTab(b.dataset.tab).catch((e) => showToast(e.message, true))));
    document.querySelectorAll("[data-goto]").forEach((b) => (b.onclick = () => switchTab(b.dataset.goto)));
    ["finance", "invest", "disputes", "decisions"].forEach((g) => $(`${g}-subtabs`).querySelectorAll(".subtab").forEach((b) => (b.onclick = () => switchSubtab(g, b.dataset.subtab))));
    $("tx-filter-btn").onclick = () => loadTransactions(); $("budget-refresh-btn").onclick = () => loadBudgets();
    $("new-account-btn").onclick = () => openAccountModal(null); $("new-tx-btn").onclick = openTxModal; $("new-budget-btn").onclick = openBudgetModal;
    $("new-holding-btn").onclick = () => openHoldingModal(null); $("new-trade-btn").onclick = openTradeModal; $("new-trade-btn-2").onclick = openTradeModal;
    $("new-dispute-btn").onclick = () => openDisputeModal(null); $("new-decision-btn").onclick = () => openDecisionModal(null); $("new-resource-btn").onclick = () => openResourceModal(null);
    $("new-project-btn").onclick = () => openProjectModal(false);
    $("hist-filter-btn").onclick = () => renderHistoryTab().catch((e) => showToast(e.message, true));
    $("hist-verify-btn").onclick = async () => {
      try {
        const v = await api("/api/history/verify");
        const badge = $("hist-verify-badge");
        badge.textContent = v.valid ? `链完整 (${v.total_entries} 条)` : `链异常 #${v.broken_id}`;
        badge.className = `badge ${v.valid ? "ok" : "danger"}`;
        showToast(v.valid ? `校验通过：共 ${v.total_entries} 条不可篡改记录，哈希链完整` : "发现哈希链异常！", !v.valid);
      } catch (e) { showToast(e.message, true); }
    };
    $("modal-close-btn").onclick = () => $("modal-dialog").close(); $("modal-cancel-btn").onclick = () => $("modal-dialog").close();

    $("targets-form").onsubmit = async (ev) => { ev.preventDefault(); try { await api("/api/invest/targets", { method: "PUT", body: JSON.stringify({ targets: Array.from(document.querySelectorAll("#targets-editor [data-target-class]")).map((r) => ({ asset_class: r.dataset.targetClass, target_pct: Number(r.querySelector(".target-pct-input").value), tolerance_pct: Number(r.querySelector(".target-tol-input").value), note: "" })) }) }); showToast("目标已保存"); await renderInvest(); } catch (e) { $("targets-error").textContent = e.message; $("targets-error").classList.remove("hidden"); } };
    $("settings-form").onsubmit = async (ev) => { ev.preventDefault(); try { await api("/api/settings", { method: "PUT", body: JSON.stringify({ family_name: $("set-family-name").value.trim(), fx_usd_cny: Number($("set-usd-cny").value), fx_hkd_cny: Number($("set-hkd-cny").value) }) }); $("sidebar-family-name").textContent = $("set-family-name").value.trim(); showToast("设置已保存"); } catch (e) { showToast(e.message, true); } };
    $("new-llm-profile-btn").onclick = () => openLlmProfileModal(null);
    $("password-form").onsubmit = async (ev) => { ev.preventDefault(); try { await api("/api/auth/change-password", { method: "POST", body: JSON.stringify({ old_password: $("pw-old").value, new_password: $("pw-new").value }) }); $("pw-old").value = ""; $("pw-new").value = ""; showToast("密码已更新"); } catch (e) { showToast(e.message, true); } };
    $("export-btn").onclick = async () => { const bundle = await api("/api/export"); const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(bundle, null, 2)], { type: "application/json" })); a.download = `homeos-backup-${todayStr()}.json`; a.click(); };
    $("import-file").onchange = async (ev) => { const f = ev.target.files?.[0]; if (!f) return; try { await api("/api/import", { method: "POST", body: await f.text() }); showToast("备份已导入"); await switchTab("overview"); } catch (e) { showToast(e.message, true); } finally { ev.target.value = ""; } };
    $("demo-btn").onclick = async () => { try { await api("/api/demo/load", { method: "POST" }); showToast("演示数据已加载"); await switchTab("overview"); } catch (e) { showToast(e.message, true); } };
    $("diag-refresh-btn").onclick = () => renderDiagnostics();
  }

  document.addEventListener("DOMContentLoaded", () => {
    applyTheme(localStorage.getItem(THEME_KEY) || "auto");
    $("tx-filter-month").value = monthStr();
    $("budget-month").value = monthStr();
    bindEvents();
    refreshAuthStatus();
  });
})();
