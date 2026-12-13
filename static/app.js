(() => {
  const THEME_KEY = "homeos_theme";
  const state = {
    tab: "overview",
    subtabs: { finance: "fin-tx", invest: "inv-holdings", decisions: "dec-matrix" },
    user: { id: 0, username: "admin", display_name: "admin", gender: "unspecified", avatar: "preset:n_star", party_side: "side_a", is_admin: true },
    accounts: [],
    holdings: [],
    decisions: [],
    resources: [],
    targets: [],
    disputes: [],
    activeDisputeId: null,
    activeDisputeDetail: null,
    activeRulingIdx: 0,
    projects: [],
    activeProjectId: null,
    activeProjectDetail: null,
    familyMembers: [],
    llmProfiles: [],
    settings: {},
    version: "1.26.12",
  };

  const GENDER_META = {
    male: ["男 ♂", "gender-male"],
    female: ["女 ♀", "gender-female"],
    other: ["其他", "gender-other"],
    unspecified: ["保密", "gender-other"],
  };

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

  function defaultAvatarForGender(g) {
    return g === "male" ? "preset:m_gentleman" : g === "female" ? "preset:f_elegant" : "preset:n_star";
  }

  function renderPresetSvg(preset) {
    const uid = `g_${preset.id.replace(/[^a-z0-9]/gi, "_")}_${Math.random().toString(36).slice(2, 6)}`;
    return `<svg viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="${uid}" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="${preset.bg[0]}"/><stop offset="100%" stop-color="${preset.bg[1]}"/></linearGradient></defs><rect width="64" height="64" fill="url(#${uid})"/>${preset.body}</svg>`;
  }

  function renderAvatarHtml(avatar, name = "", gender = "unspecified", sizeCls = "avatar-sm") {
    const ring = gender === "male" ? "avatar-ring-male" : gender === "female" ? "avatar-ring-female" : "avatar-ring-other";
    const val = (avatar || "").trim() || defaultAvatarForGender(gender);
    if (val.startsWith("data:image/")) {
      return `<span class="avatar ${sizeCls} ${ring}" title="${esc(name)}"><img src="${esc(val)}" alt="${esc(name)}" /></span>`;
    }
    const preset = AVATAR_PRESETS.find((p) => p.id === val) || AVATAR_PRESETS.find((p) => p.id === defaultAvatarForGender(gender)) || AVATAR_PRESETS[0];
    return `<span class="avatar ${sizeCls} ${ring}" title="${esc(name || preset.label)}">${renderPresetSvg(preset)}</span>`;
  }

  function renderGenderBadge(gender) {
    const [txt, cls] = GENDER_META[gender] || GENDER_META.unspecified;
    return `<span class="gender-pill ${cls}">${esc(txt)}</span>`;
  }

  function memberByIdOrName(userId, fallbackName) {
    const list = state.familyMembers || [];
    if (userId) {
      const m = list.find((x) => x.id === Number(userId));
      if (m) return m;
    }
    if (fallbackName) {
      const m = list.find((x) => x.display_name === fallbackName || x.username === fallbackName);
      if (m) return m;
    }
    return null;
  }

  function compressAvatarFile(file) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onerror = () => reject(new Error("读取图片失败"));
      reader.onload = () => {
        const img = new Image();
        img.onerror = () => reject(new Error("不支持的图片格式"));
        img.onload = () => {
          const canvas = document.createElement("canvas");
          canvas.width = 160;
          canvas.height = 160;
          const ctx = canvas.getContext("2d");
          const side = Math.min(img.width, img.height);
          const sx = Math.floor((img.width - side) / 2);
          const sy = Math.floor((img.height - side) / 2);
          ctx.drawImage(img, sx, sy, side, side, 0, 0, 160, 160);
          resolve(canvas.toDataURL("image/jpeg", 0.84));
        };
        img.src = reader.result;
      };
      reader.readAsDataURL(file);
    });
  }

  function mountAvatarPicker(containerEl, initialValue, initialGender, genderSelectEl) {
    if (!containerEl) return null;
    let current = (initialValue || "").trim() || defaultAvatarForGender(initialGender || "unspecified");
    let customPicked = Boolean(initialValue);

    const draw = () => {
      const g = genderSelectEl ? genderSelectEl.value : initialGender || "unspecified";
      containerEl.innerHTML = `
        <div class="avatar-upload-bar">
          <div class="js-av-preview">${renderAvatarHtml(current, "当前头像", g, "avatar-lg")}</div>
          <div style="display:flex;flex-direction:column;gap:4px;">
            <label class="btn btn-secondary btn-sm file-btn">上传本地照片<input type="file" accept="image/jpeg,image/png,image/webp" class="js-av-file" hidden /></label>
            <span class="muted" style="font-size:11px;">支持点选下方精美头像或上传个人照片（自动正方形裁剪）</span>
          </div>
        </div>
        <div class="avatar-picker-grid">
          ${AVATAR_PRESETS.map((p) => `<button type="button" class="avatar-choice ${current === p.id ? "active" : ""}" data-preset="${p.id}" title="${esc(p.label)}">${renderAvatarHtml(p.id, p.label, p.g, "avatar-md")}</button>`).join("")}
        </div>
      `;
      containerEl.querySelectorAll(".avatar-choice").forEach((btn) => {
        btn.onclick = () => {
          current = btn.dataset.preset;
          customPicked = true;
          draw();
        };
      });
      const fileInp = containerEl.querySelector(".js-av-file");
      if (fileInp) {
        fileInp.onchange = async (ev) => {
          const f = ev.target.files?.[0];
          if (!f) return;
          try {
            current = await compressAvatarFile(f);
            customPicked = true;
            draw();
          } catch (e) { showToast(e.message, true); }
        };
      }
    };

    if (genderSelectEl) {
      genderSelectEl.addEventListener("change", () => {
        if (!customPicked || !current.startsWith("data:image/")) {
          if (!customPicked) current = defaultAvatarForGender(genderSelectEl.value);
        }
        draw();
      });
    }
    draw();
    return {
      getValue: () => current,
      setValue: (v) => { current = v; draw(); },
    };
  }

  let setupAvatarPicker = null;
  let joinAvatarPicker = null;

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

  function showToast(msg, isError = false) {
    const el = $("toast-banner");
    el.textContent = msg;
    el.classList.remove("hidden");
    el.style.borderColor = isError ? "var(--red)" : "var(--accent)";
    el.style.background = isError ? "var(--red-soft)" : "var(--accent-soft)";
    clearTimeout(state.toastTimer);
    state.toastTimer = setTimeout(() => el.classList.add("hidden"), 3800);
  }

  async function api(path, options = {}) {
    const opts = {
      credentials: "include",
      headers: { "Content-Type": "application/json", ...(options.headers || {}) },
      ...options,
    };
    const res = await fetch(path, opts);
    const data = await res.json().catch(() => ({}));
    if (res.status === 401 && !path.startsWith("/api/auth/")) {
      showAuthGate(true, false);
      throw new Error(data.error || "请先登录");
    }
    if (!res.ok) throw new Error(data.error || `请求失败 (${res.status})`);
    return data;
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
      $("sidebar-version").textContent = `v${info.version || state.version}`;
      $("active-origin-text").textContent = window.location.origin;
      return;
    }
    $("app-shell").classList.add("hidden");
    $("auth-gate").classList.remove("hidden");
    $("auth-family-title").textContent = info.family_name || "HomeOS";
    $("auth-version-badge").textContent = `v${info.version || state.version}`;
    $("setup-panel").classList.toggle("hidden", initialized);
    $("login-panel").classList.toggle("hidden", !initialized);
  }

  async function bootstrap() {
    applyTheme(localStorage.getItem(THEME_KEY) || "auto");
    $("tx-filter-month").value = monthStr();
    $("budget-month").value = monthStr();
    try {
      const auth = await api("/api/auth/status");
      state.version = auth.version || state.version;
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
      showToast(e.message, true);
    }
  }

  const TAB_META = {
    overview: ["家庭财富总览", "实时汇总现金账户、投资组合、净资产、争议裁决与待办决策"],
    projects: ["家庭项目与进展追踪", "查看各项事务实时进度，支持追加进展与修订本人提交内容，变更永久留痕"],
    finance: ["财务与现金流", "管理多账户余额、日常收支、预算控制与月度储蓄率"],
    invest: ["投资与再平衡", "追踪跨市场持仓盈亏、交易成本与大类资产配置偏离"],
    disputes: ["家庭争议与 AI 五步裁判", "双方独立账号举证道理，AI 分步边界裁决（严禁和稀泥），沉淀事后进展与反思"],
    decisions: ["家庭决策与资源", "重大事项加权评分决策矩阵，以及保单/房产/订阅到期管理"],
    history: ["不可更改历史记录（SHA-256 哈希链）", "物理防修改防删除的家庭全量审计日志，支持随时校验哈希链完整性"],
    settings: ["系统设置、家庭成员与 AI 配置", "管理同家庭双账号与邀请码、大模型裁判接口、汇率及数据备份"],
    diagnostics: ["系统调试诊断", "服务探针、数据库统计与脱敏运行日志"],
  };

  async function switchTab(tab) {
    state.tab = tab;
    document.querySelectorAll("#main-nav .nav-item").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
    document.querySelectorAll(".tab-panel").forEach((p) => {
      const active = p.id === `tab-${tab}`;
      p.classList.toggle("hidden", !active);
      p.classList.toggle("active", active);
    });
    const meta = TAB_META[tab] || ["HomeOS", ""];
    $("page-title").textContent = meta[0];
    $("page-subtitle").textContent = meta[1];

    if (tab === "overview") await renderOverview();
    if (tab === "projects") await renderProjectsTab();
    if (tab === "finance") await renderFinance();
    if (tab === "invest") await renderInvest();
    if (tab === "disputes") await renderDisputesTab();
    if (tab === "decisions") await renderDecisionsTab();
    if (tab === "history") await renderHistoryTab();
    if (tab === "settings") await renderSettings();
    if (tab === "diagnostics") await renderDiagnostics();
  }

  function switchSubtab(group, subtabId) {
    state.subtabs[group] = subtabId;
    const box = $(`${group}-subtabs`);
    box.querySelectorAll(".subtab").forEach((b) => b.classList.toggle("active", b.dataset.subtab === subtabId));
    box.parentElement.querySelectorAll(".subtab-panel").forEach((p) => {
      const on = p.id === `subtab-${subtabId}`;
      p.classList.toggle("hidden", !on);
      p.classList.toggle("active", on);
    });
  }

  /* ---------------- Overview ---------------- */
  async function renderOverview() {
    const [ov, cf] = await Promise.all([api("/api/overview"), api("/api/finance/cashflow?months=6")]);
    const k = ov.kpis;
    $("overview-kpis").innerHTML = [
      ["家庭总财富(含资源估值)", `¥${fmtCents(k.total_wealth_cents)}`, "流动净资产 + 实物/保单估值"],
      ["流动净资产", `¥${fmtCents(k.liquid_net_worth_cents)}`, `现金 ¥${fmtCents(k.cash_assets_cents)} · 负债 ¥${fmtCents(k.liabilities_cents)}`],
      ["投资总市值", `¥${fmtCents(k.invest_assets_cents)}`, `未实现盈亏 ${k.invest_pnl_cny >= 0 ? "+" : ""}¥${fmtMoney(k.invest_pnl_cny)}`],
      [`本月结余 (${ov.month})`, `¥${fmtCents(k.month_net_cents)}`, `进行中项目 ${k.active_projects_count || 0} · 争议 ${k.open_disputes_count || 0} · 审计 ${k.history_count || 0} 条`],
    ]
      .map(([l, v, s]) => `<div class="kpi-card"><div class="kpi-label">${esc(l)}</div><div class="kpi-val">${esc(v)}</div><div class="kpi-sub">${esc(s)}</div></div>`)
      .join("");

    renderCashflowSvg($("overview-cashflow-chart"), cf.series || []);
    renderAllocationSvg($("overview-allocation-chart"), ov.rebalance || []);

    $("overview-decisions").innerHTML = ov.pending_decisions.length
      ? ov.pending_decisions.map((d) => `<div class="card" style="margin-bottom:8px;padding:10px 12px;"><div style="display:flex;justify-content:space-between;"><strong>${esc(d.title)}</strong><span class="badge warn">评分 ${d.weighted_score}</span></div><div class="muted" style="font-size:12px;">${esc(d.category)} · ¥${fmtCents(d.estimated_cost_cents)}</div></div>`).join("")
      : `<p class="muted">暂无待决事项。</p>`;

    $("overview-resources").innerHTML = ov.expiring_resources.length
      ? ov.expiring_resources.map((r) => `<div class="card" style="margin-bottom:8px;padding:10px 12px;"><div style="display:flex;justify-content:space-between;"><strong>${esc(r.name)}</strong><span class="badge ${r.days_until_expiry <= 15 ? "danger" : "warn"}">${r.days_until_expiry} 天后到期</span></div><div class="muted" style="font-size:12px;">${esc(r.resource_type)} · ${esc(r.expires_on)}</div></div>`).join("")
      : `<p class="muted">60 天内无即将到期资源。</p>`;
  }

  function renderCashflowSvg(el, series) {
    if (!series.length) { el.innerHTML = `<span class="muted">暂无流水数据</span>`; return; }
    const w = 420, h = 190, padL = 12, padB = 26;
    const maxVal = Math.max(1, ...series.map((s) => Math.max(s.income_cents, s.expense_cents)));
    const slotW = (w - padL * 2) / series.length, barW = Math.min(18, slotW * 0.34);
    el.innerHTML = `<svg viewBox="0 0 ${w} ${h}" width="100%" height="190">${series.map((s, i) => {
      const x0 = padL + i * slotW + slotW * 0.16;
      const ih = Math.round((s.income_cents / maxVal) * (h - padB - 20));
      const eh = Math.round((s.expense_cents / maxVal) * (h - padB - 20));
      return `<rect x="${x0}" y="${h - padB - ih}" width="${barW}" height="${ih}" rx="3" fill="#059669"></rect>
              <rect x="${x0 + barW + 3}" y="${h - padB - eh}" width="${barW}" height="${eh}" rx="3" fill="#dc2626"></rect>
              <text x="${x0 + barW}" y="${h - 8}" text-anchor="middle" font-size="10" fill="currentColor" opacity="0.7">${esc(s.month.slice(5))}</text>`;
    }).join("")}</svg>`;
  }

  function renderAllocationSvg(el, items) {
    const active = items.filter((i) => i.current_value_cny > 0);
    if (!active.length) { el.innerHTML = `<span class="muted">暂无持仓资产</span>`; return; }
    const colors = { equity: "#0f766e", fund: "#2563eb", bond: "#059669", cash: "#d97706", other: "#7c3aed" };
    const total = active.reduce((a, b) => a + b.current_value_cny, 0);
    let offset = 0; const r = 56, c = 2 * Math.PI * r;
    const segs = active.map((i) => {
      const dash = (i.current_value_cny / total) * c;
      const s = `<circle cx="80" cy="85" r="${r}" fill="none" stroke="${colors[i.asset_class] || "#64748b"}" stroke-width="22" stroke-dasharray="${dash} ${c - dash}" stroke-dashoffset="${-offset}" transform="rotate(-90 80 85)"></circle>`;
      offset += dash;
      return s;
    }).join("");
    const legend = active.map((i) => `<div style="display:flex;align-items:center;gap:6px;font-size:12px;"><span style="width:10px;height:10px;border-radius:3px;background:${colors[i.asset_class] || "#64748b"};"></span><span>${esc(CLASS_LABEL[i.asset_class] || i.asset_class)}</span><strong>${i.actual_pct.toFixed(1)}%</strong></div>`).join("");
    el.innerHTML = `<div style="display:flex;align-items:center;gap:18px;flex-wrap:wrap;justify-content:center;"><svg viewBox="0 0 160 170" width="150" height="160">${segs}</svg><div class="stack-sm">${legend}</div></div>`;
  }

  /* ---------------- Finance ---------------- */
  async function renderFinance() {
    const accRes = await api("/api/finance/accounts");
    state.accounts = accRes.items || [];
    const sel = $("tx-filter-account"), prev = sel.value;
    sel.innerHTML = `<option value="">全部账户</option>` + state.accounts.map((a) => `<option value="${a.id}">${esc(a.name)}</option>`).join("");
    sel.value = prev;
    $("accounts-grid").innerHTML = state.accounts.length
      ? state.accounts.map((a) => `<div class="card"><div class="card-header"><strong>${esc(a.name)}</strong><span class="badge ${a.is_liability ? "danger" : "ok"}">${esc(ACCOUNT_TYPE_LABEL[a.account_type] || a.account_type)}</span></div><div class="kpi-val ${a.is_liability ? "neg" : ""}">${a.is_liability ? "待还 " : ""}${esc(a.currency)} ${fmtCents(a.balance_cents)}</div><div class="muted" style="font-size:12px;margin:6px 0;">${esc(a.institution || "未填机构")} · ${esc(a.note || "")}</div><div class="btn-group"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editAccount(${a.id})" type="button">编辑</button><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteAccount(${a.id})" type="button">删除</button></div></div>`).join("")
      : `<div class="card muted">暂无账户，点击右上角「新增账户」。</div>`;
    await Promise.all([loadTransactions(), loadBudgets(), loadCashflow()]);
  }

  async function loadTransactions() {
    const p = new URLSearchParams();
    if ($("tx-filter-month").value) p.set("month", $("tx-filter-month").value);
    if ($("tx-filter-account").value) p.set("account_id", $("tx-filter-account").value);
    if ($("tx-filter-type").value) p.set("tx_type", $("tx-filter-type").value);
    if ($("tx-filter-q").value.trim()) p.set("q", $("tx-filter-q").value.trim());
    const res = await api(`/api/finance/transactions?${p.toString()}`);
    const tl = { income: "收入", expense: "支出", transfer: "转账" };
    $("tx-tbody").innerHTML = (res.items || []).length
      ? res.items.map((t) => `<tr><td>${esc(t.occurred_on)}</td><td><span class="badge">${tl[t.tx_type] || t.tx_type}</span></td><td>${esc(t.category)}</td><td>${t.tx_type === "transfer" ? `${esc(t.account_name)} → ${esc(t.transfer_to_account_name || "")}` : esc(t.account_name)}</td><td>${esc(t.merchant || t.note || "-")}</td><td class="num ${t.tx_type === "income" ? "pos" : t.tx_type === "expense" ? "neg" : ""}">${t.tx_type === "income" ? "+" : t.tx_type === "expense" ? "-" : ""}¥${fmtCents(t.amount_cents)}</td><td><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteTx(${t.id})" type="button">删除</button></td></tr>`).join("")
      : `<tr><td colspan="7" class="muted">当前条件下暂无流水记录</td></tr>`;
  }

  async function loadBudgets() {
    const m = $("budget-month").value || monthStr();
    const res = await api(`/api/finance/budgets?month=${encodeURIComponent(m)}`);
    $("budgets-list").innerHTML = (res.items || []).length
      ? res.items.map((b) => `<div class="card"><div class="card-header"><strong>${esc(b.category)}</strong><span class="badge ${b.over_budget ? "danger" : "ok"}">${b.usage_pct.toFixed(1)}%</span></div><div style="font-size:13px;">已用 ¥${fmtCents(b.spent_cents)} / 限额 ¥${fmtCents(b.limit_cents)}</div><div class="progress-track"><div class="progress-fill ${b.over_budget ? "over" : ""}" style="width:${Math.min(100, b.usage_pct)}%"></div></div><div style="display:flex;justify-content:space-between;"><span class="muted" style="font-size:12px;">剩余 ¥${fmtCents(b.remaining_cents)}</span><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteBudget(${b.id})" type="button">删除</button></div></div>`).join("")
      : `<div class="card muted">本月尚未设置分类预算。</div>`;
  }

  async function loadCashflow() {
    const res = await api("/api/finance/cashflow?months=12");
    $("cashflow-tbody").innerHTML = (res.series || []).length
      ? res.series.slice().reverse().map((s) => `<tr><td>${esc(s.month)}</td><td class="num pos">¥${fmtCents(s.income_cents)}</td><td class="num neg">¥${fmtCents(s.expense_cents)}</td><td class="num ${s.net_cents >= 0 ? "pos" : "neg"}">¥${fmtCents(s.net_cents)}</td><td class="num">${s.savings_rate_pct.toFixed(1)}%</td></tr>`).join("")
      : `<tr><td colspan="5" class="muted">暂无现金流统计</td></tr>`;
    $("cashflow-active-month").textContent = res.active_month || "";
    $("cashflow-categories").innerHTML = (res.expense_categories || []).length
      ? res.expense_categories.map((c) => `<div style="margin-bottom:10px;"><div style="display:flex;justify-content:space-between;font-size:13px;"><span>${esc(c.category)}</span><span>¥${fmtCents(c.amount_cents)} (${c.share_pct.toFixed(1)}%)</span></div><div class="progress-track"><div class="progress-fill" style="width:${Math.min(100, c.share_pct)}%"></div></div></div>`).join("")
      : `<p class="muted">当月暂无支出分类数据。</p>`;
  }

  /* ---------------- Invest ---------------- */
  async function renderInvest() {
    const [sum, holdRes, tradeRes, targetRes] = await Promise.all([
      api("/api/invest/summary"), api("/api/invest/holdings"), api("/api/invest/trades"), api("/api/invest/targets"),
    ]);
    state.holdings = holdRes.items || [];
    state.targets = targetRes.items || [];
    $("invest-kpis").innerHTML = [
      ["持仓总市值(CNY)", `¥${fmtMoney(sum.total_market_value_cny)}`, `${sum.holdings_count} 只标的`],
      ["总投入成本", `¥${fmtMoney(sum.total_cost_cny)}`, `累计分红 ¥${fmtMoney(sum.total_dividends_cny)}`],
      ["未实现盈亏", `${sum.unrealized_pnl_cny >= 0 ? "+" : ""}¥${fmtMoney(sum.unrealized_pnl_cny)}`, `收益率 ${sum.unrealized_pnl_pct.toFixed(2)}%`],
      ["前五大持仓集中度", `${sum.top5_concentration_pct.toFixed(1)}%`, "分散度参考"],
    ].map(([l, v, s]) => `<div class="kpi-card"><div class="kpi-label">${esc(l)}</div><div class="kpi-val">${esc(v)}</div><div class="kpi-sub">${esc(s)}</div></div>`).join("");

    $("holdings-tbody").innerHTML = state.holdings.length
      ? state.holdings.map((h) => `<tr><td><strong>${esc(h.symbol)}</strong> ${esc(h.name)}</td><td><span class="badge">${esc(CLASS_LABEL[h.asset_class] || h.asset_class)}</span></td><td>${esc(h.market)} / ${esc(h.currency)}</td><td class="num">${h.quantity}</td><td class="num">${fmtMoney(h.avg_cost)}</td><td class="num">${fmtMoney(h.current_price)}</td><td class="num">¥${fmtMoney(h.market_value_cny)}</td><td class="num ${h.unrealized_pnl_cny >= 0 ? "pos" : "neg"}">${h.unrealized_pnl_cny >= 0 ? "+" : ""}¥${fmtMoney(h.unrealized_pnl_cny)} (${h.unrealized_pnl_pct.toFixed(1)}%)</td><td><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editHolding(${h.id})" type="button">编辑</button> <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteHolding(${h.id})" type="button">删除</button></td></tr>`).join("")
      : `<tr><td colspan="9" class="muted">暂无持仓</td></tr>`;

    const sl = { buy: "买入", sell: "卖出", dividend: "分红" };
    $("trades-tbody").innerHTML = (tradeRes.items || []).length
      ? tradeRes.items.map((t) => `<tr><td>${esc(t.traded_on)}</td><td>${esc(t.symbol)} ${esc(t.holding_name)}</td><td><span class="badge">${sl[t.side] || t.side}</span></td><td class="num">${t.quantity}</td><td class="num">${fmtMoney(t.price)}</td><td class="num">${fmtMoney(t.fee)}</td><td class="num">${fmtMoney(t.total_amount)}</td><td>${esc(t.note || "-")}</td><td><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteTrade(${t.id})" type="button">撤销</button></td></tr>`).join("")
      : `<tr><td colspan="9" class="muted">暂无交易记录</td></tr>`;

    const sm = { ok: `<span class="badge ok">均衡</span>`, over: `<span class="badge danger">超配</span>`, under: `<span class="badge warn">低配</span>` };
    $("rebalance-tbody").innerHTML = (sum.rebalance || []).map((r) => `<tr><td>${esc(CLASS_LABEL[r.asset_class] || r.asset_class)}</td><td class="num">¥${fmtMoney(r.current_value_cny)}</td><td class="num">${r.actual_pct.toFixed(1)}%</td><td class="num">${r.target_pct.toFixed(1)}%</td><td class="num">${r.diff_pct >= 0 ? "+" : ""}${r.diff_pct.toFixed(1)}%</td><td>${sm[r.status] || r.status}</td><td class="num">${r.suggested_action_cny >= 0 ? `+¥${fmtMoney(r.suggested_action_cny)} (补仓)` : `-¥${fmtMoney(Math.abs(r.suggested_action_cny))} (减仓)`}</td></tr>`).join("");

    $("targets-editor").innerHTML = state.targets.map((t) => `<div class="field-row" data-target-class="${esc(t.asset_class)}"><label>${esc(CLASS_LABEL[t.asset_class] || t.asset_class)}</label><div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;"><input class="target-pct-input" type="number" step="0.5" value="${t.target_pct}" /><input class="target-tol-input" type="number" step="0.5" value="${t.tolerance_pct}" /></div></div>`).join("");
  }

  /* ---------------- Disputes & AI Boundary Ruling ---------------- */
  const PROVIDER_LABEL = {
    openai_compatible: "OpenAI 兼容",
    anthropic: "Anthropic Claude",
    gemini: "Google Gemini",
  };
  const LLM_PRESETS = {
    deepseek: { name: "DeepSeek Chat", provider: "openai_compatible", base_url: "https://api.deepseek.com/v1", model_name: "deepseek-chat" },
    openai: { name: "OpenAI GPT-4o-mini", provider: "openai_compatible", base_url: "https://api.openai.com/v1", model_name: "gpt-4o-mini" },
    anthropic: { name: "Claude Sonnet", provider: "anthropic", base_url: "https://api.anthropic.com/v1", model_name: "claude-sonnet-4-20250514" },
    gemini: { name: "Gemini 2.5 Flash", provider: "gemini", base_url: "https://generativelanguage.googleapis.com/v1beta", model_name: "gemini-2.5-flash" },
    glm: { name: "智谱 GLM-4", provider: "openai_compatible", base_url: "https://open.bigmodel.cn/api/paas/v4", model_name: "glm-4-plus" },
    qwen: { name: "通义千问 Qwen", provider: "openai_compatible", base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1", model_name: "qwen-plus" },
    ollama: { name: "本地 Ollama", provider: "openai_compatible", base_url: "http://127.0.0.1:11434/v1", model_name: "qwen2.5:14b" },
  };

  async function renderDisputesTab() {
    const [res, llmRes, contractRes] = await Promise.all([
      api("/api/disputes"),
      api("/api/llm/profiles").catch(() => ({ items: [] })),
      api("/api/contracts").catch(() => ({ items: [] })),
    ]);
    state.llmProfiles = llmRes.items || [];
    state.disputes = res.items || [];
    const contracts = contractRes.items || [];
    if ($("contracts-list")) {
      $("contracts-list").innerHTML = contracts.length
        ? contracts.map((c) => `<div class="card">
            <div class="card-header">
              <div>
                <strong>${esc(c.title)}</strong>
                <div class="muted" style="font-size:12px;">分类：${esc(c.category)} · ${c.status === "active" ? "生效中" : "已归档"}</div>
              </div>
              <span class="badge ${c.status === "active" ? "ok" : ""}">${c.status === "active" ? "已立契约" : "已归档"}</span>
            </div>
            <div style="font-size:13px;margin:6px 0;"><strong>如果 (触发条件)：</strong>${esc(c.if_trigger)}</div>
            <div style="font-size:13px;margin:6px 0;"><strong>那么 (执行规则)：</strong>${esc(c.then_rule)}</div>
            <div class="muted" style="font-size:11px;display:flex;justify-content:space-between;align-items:center;margin-top:8px;">
              <span>双方已签署：${c.agreed_by_a ? "甲✓" : "甲待"} / ${c.agreed_by_b ? "乙✓" : "乙待"} · ${esc((c.created_at || "").slice(0, 10))}</span>
              ${c.status === "active" ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.archiveContract(${c.id})" type="button">归档废止</button>` : ""}
            </div>
          </div>`).join("")
        : `<div class="card muted">暂无家庭契约。争议结案并双方签字翻篇后，会自动沉淀为「If-Then 家庭契约」。</div>`;
    }
    if (!state.disputes.length) {
      state.activeDisputeId = null;
      $("dispute-list").innerHTML = `<div class="card muted">暂无争议事项，点击右上角发起。</div>`;
      $("dispute-detail-pane").innerHTML = `<div class="card muted">发起争议后，双方可各自使用自己的家庭账号提交道理，再由 AI 分五步判断边界并记录进展反思。</div>`;
      return;
    }
    if (!state.activeDisputeId || !state.disputes.some((d) => d.id === state.activeDisputeId)) {
      state.activeDisputeId = state.disputes[0].id;
    }
    const statusMap = { open: ["待裁决", "warn"], ruled: ["已裁决跟踪中", "ok"], resolved: ["已解决归档", "ok"], archived: ["已归档", ""] };
    $("dispute-list").innerHTML = state.disputes
      .map((d) => {
        const [stTxt, stCls] = statusMap[d.status] || [d.status, ""];
        const ratioTxt = d.latest_ruling ? `${d.latest_ruling.ratio_side_a}% : ${d.latest_ruling.ratio_side_b}%` : "未裁决";
        const sealedTag = d.is_sealed ? `<span class="badge ok">🔒 已翻篇</span>` : (d.blind_mode && !d.blind_unlocked ? `<span class="badge warn">🙈 双盲中</span>` : "");
        return `<button class="dispute-item ${d.id === state.activeDisputeId ? "active" : ""}" onclick="window.__homeos.selectDispute(${d.id})" type="button">
          <div style="display:flex;justify-content:space-between;gap:6px;margin-bottom:4px;">
            <strong>${esc(d.title)}</strong>
            <span class="badge ${stCls}">${stTxt}</span>
          </div>
          <div class="muted" style="font-size:12px;">${esc(d.category)} · ${esc(d.side_a_label)}(${d.side_a_count}) vs ${esc(d.side_b_label)}(${d.side_b_count}) ${sealedTag}</div>
          <div class="muted" style="font-size:11px;margin-top:3px;">裁决比：${ratioTxt} · 反思：${d.reflections_count} 条</div>
        </button>`;
      })
      .join("");

    await loadDisputeDetail(state.activeDisputeId);
  }

  async function loadDisputeDetail(disputeId) {
    const res = await api(`/api/disputes/${disputeId}`);
    state.activeDisputeDetail = res;
    const d = res.dispute;
    const args = res.arguments || [];
    const rulings = res.rulings || [];
    const reflections = res.reflections || [];
    const matchingContracts = res.matching_contracts || [];
    if (state.activeRulingIdx >= rulings.length) state.activeRulingIdx = 0;

    const sideAArgs = args.filter((a) => a.party_side === "side_a");
    const sideBArgs = args.filter((a) => a.party_side === "side_b");

    const stepStates = [
      { label: "1. 定焦议题", cls: "done" },
      { label: "2. 双盲各自陈述", cls: !d.blind_mode || d.blind_unlocked ? "done" : "active" },
      { label: "3. 事实对齐", cls: d.is_sealed || rulings.length ? "done" : (d.blind_unlocked && args.length ? "active" : "") },
      { label: "4. AI 边界裁决", cls: d.is_sealed ? "done" : (rulings.length ? "active" : "") },
      { label: "5. 签字翻篇立契约", cls: d.is_sealed ? "done" : (rulings.length ? "active" : "") },
    ];
    const wizardHtml = `<div class="wizard-steps">${stepStates.map((s) => `<div class="wizard-step ${s.cls}">${s.label}</div>`).join("")}</div>`;

    const contractHintHtml = matchingContracts.length
      ? `<div class="notice" style="font-size:12px;margin-bottom:10px;">
          <strong>📜 本类目已有生效家庭契约（避免重复争吵）：</strong>
          ${matchingContracts.map((c) => `<div style="margin-top:4px;">• <strong>${esc(c.title)}</strong>：若 ${esc(c.if_trigger)} → 则 ${esc(c.then_rule)}</div>`).join("")}
        </div>`
      : "";

    const agreedArgs = args.filter((a) => a.fact_ack_status === "agreed");
    const disputedOrPending = args.filter((a) => a.fact_ack_status !== "agreed");
    const consensusHtml = d.blind_unlocked
      ? `<div class="consensus-strip">
          <div class="consensus-box">
            <strong style="color:var(--ok,#16a34a);">✓ 已对齐事实 (${agreedArgs.length})</strong>
            <div class="muted" style="margin-top:4px;">${agreedArgs.length ? agreedArgs.map((a) => esc(a.title)).join(" · ") : "尚无双方确认一致的事实，请先对对方陈述做「认可/异议」对齐。"}</div>
          </div>
          <div class="consensus-box">
            <strong style="color:var(--gold,#d97706);">⚡ 待核查 / 争议焦点 (${disputedOrPending.length})</strong>
            <div class="muted" style="margin-top:4px;">${disputedOrPending.length ? disputedOrPending.map((a) => `${esc(a.title)}${a.fact_ack_status === "disputed" ? "(有异议)" : ""}`).join(" · ") : "全部事实陈述已对齐"}</div>
          </div>
        </div>`
      : "";

    const blindBannerHtml = d.blind_mode && !d.blind_unlocked
      ? `<div class="notice" style="margin-bottom:10px;display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;">
          <div>
            <strong>🙈 双盲冷静陈述中</strong>：对方已写 ${d.hidden_opponent_count || 0} 条道理（暂隐藏内容，避免实时顶嘴）。
            状态：${esc(d.side_a_label)} ${d.side_a_ready ? "已亮牌✓" : "整理中"} · ${esc(d.side_b_label)} ${d.side_b_ready ? "已亮牌✓" : "整理中"}
          </div>
          <button class="btn btn-primary btn-sm" onclick="window.__homeos.markDisputeReady()" type="button">整理完毕 · 亮牌对齐</button>
        </div>`
      : "";

    const ackBadge = (a) => {
      if (a.fact_ack_status === "agreed") return `<span class="badge ok">✓ 对方认可事实</span>`;
      if (a.fact_ack_status === "disputed") return `<span class="badge danger" title="${esc(a.fact_ack_note || "")}">✗ 对方有异议：${esc(a.fact_ack_note || "")}</span>`;
      return `<span class="badge">待对方核验</span>`;
    };

    const renderArgList = (list) =>
      list.length
        ? list
            .map(
              (a) => {
                const mem = memberByIdOrName(a.author_user_id, a.author_name);
                const avHtml = renderAvatarHtml(mem?.avatar, a.author_name, mem?.gender || (a.party_side === "side_b" ? "female" : "male"), "avatar-xs");
                const refsHtml = (a.refs && a.refs.length)
                  ? `<div class="ref-chip-list">${a.refs.map((r, idx) => `<button type="button" class="ref-chip" onclick="window.__homeos.previewRefChip(${a.id}, ${idx})">📎 ${esc(r.label)}</button>`).join("")}</div>`
                  : "";
                const ackBtns = !d.is_sealed && a.can_ack
                  ? `<div class="btn-group">
                      <button class="btn btn-ghost btn-sm" onclick="window.__homeos.ackArgFact(${a.id}, 'agreed')" type="button">✓ 认可事实</button>
                      <button class="btn btn-ghost btn-sm" onclick="window.__homeos.ackArgFact(${a.id}, 'disputed')" type="button">✗ 有异议</button>
                    </div>`
                  : "";
                return `<div class="arg-card">
                <div style="display:flex;justify-content:space-between;gap:6px;align-items:center;flex-wrap:wrap;">
                  <strong>${esc(a.title)}</strong>
                  <div style="display:flex;gap:4px;align-items:center;flex-wrap:wrap;">
                    ${ackBadge(a)}
                    <span class="badge">${esc(ARG_TYPE_LABEL[a.arg_type] || a.arg_type)} · 权重${a.weight_claim}</span>
                  </div>
                </div>
                <div style="font-size:13px;margin:6px 0;white-space:pre-wrap;">${esc(a.content)}</div>
                ${refsHtml}
                <div style="display:flex;justify-content:space-between;align-items:center;font-size:11px;gap:6px;flex-wrap:wrap;" class="muted">
                  <span style="display:inline-flex;align-items:center;gap:5px;">${avHtml}提出人：${esc(a.author_name)}</span>
                  ${
                    !d.is_sealed && a.can_edit
                      ? `<div class="btn-group">
                          <button class="btn btn-ghost btn-sm" onclick="window.__homeos.editArg(${a.id})" type="button">编辑</button>
                          <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteArg(${a.id})" type="button">删除</button>
                        </div>`
                      : (ackBtns || `<span>${d.is_sealed ? "（已翻篇封存）" : "（对方陈述只读）"}</span>`)
                  }
                </div>
              </div>`;
              }
            )
            .join("")
        : `<div class="muted" style="font-size:13px;">${d.blind_mode && !d.blind_unlocked ? "双盲亮牌前仅显示己方陈述" : "暂未提交道理"}</div>`;

    const currentRuling = rulings[state.activeRulingIdx] || null;
    const rulingHtml = currentRuling
      ? renderRulingBlock(currentRuling, d, rulings)
      : `<div class="muted">双方摆明道理后，点击右上角「发起 AI 五步边界裁决」生成非和稀泥裁决书。</div>`;

    const reflHtml = reflections.length
      ? reflections
          .map(
            (r) => `<div class="arg-card">
              <div style="display:flex;justify-content:space-between;gap:8px;align-items:center;">
                <div>
                  <span class="badge ok">${esc(REFL_TYPE_LABEL[r.entry_type] || r.entry_type)}</span>
                  <strong>${esc(r.author_name)}</strong>
                  <span class="badge">${esc(SIDE_LABEL[r.party_side] || r.party_side)}</span>
                </div>
                <span class="muted" style="font-size:12px;">${esc(r.happened_on)} · 评分 ${r.outcome_rating}/5</span>
              </div>
              <div style="font-size:13px;margin:6px 0;">${esc(r.content)}</div>
              ${
                r.can_delete
                  ? `<button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteReflection(${r.id})" type="button">删除</button>`
                  : ""
              }
            </div>`
          )
          .join("")
      : `<div class="muted">尚无事后进展或复盘记录，执行后请及时补充，便于复盘家庭规则是否有效。</div>`;

    const closureCardHtml = d.is_sealed
      ? `<div class="card">
          <div class="card-header">
            <h3>🔒 争议已翻篇封存</h3>
            <span class="sealed-stamp">已结案 · 不可再翻旧账</span>
          </div>
          <div style="font-size:13px;" class="muted">双方已签字确认结案（封存时间：${esc((d.closed_at || "").slice(0, 19).replace("T", " "))}）。原论点已锁定不可篡改，已沉淀至「已生效家庭契约墙」。</div>
        </div>`
      : `<div class="card">
          <div class="card-header">
            <h3>签字翻篇与「If-Then」家庭契约</h3>
            <span class="badge">${esc(d.side_a_label)} ${d.side_a_closed ? "已签✓" : "待签"} · ${esc(d.side_b_label)} ${d.side_b_closed ? "已签✓" : "待签"}</span>
          </div>
          <div class="muted" style="font-size:12px;margin-bottom:8px;">双方签字后，本争议将永久封存（禁止继续追加/翻旧账），并把共识规则写入家庭契约墙：</div>
          <div class="field-row"><label>契约标题</label><input id="close-contract-title" value="${esc(d.title)}约定" /></div>
          <div class="field-row"><label>如果 (触发)</label><input id="close-if-trigger" placeholder="如：单笔家庭非刚需支出超过 1000 元时" /></div>
          <div class="field-row"><label>那么 (执行)</label><input id="close-then-rule" placeholder="如：需提前在 HomeOS 同步说明并经另一方确认后再付款" /></div>
          <div style="display:flex;justify-content:flex-end;margin-top:8px;">
            <button class="btn btn-primary btn-sm" onclick="window.__homeos.signDisputeClose()" type="button">同意结案并翻篇签字</button>
          </div>
        </div>`;

    $("dispute-detail-pane").innerHTML = `
      ${wizardHtml}
      ${contractHintHtml}
      ${blindBannerHtml}
      ${consensusHtml}
      <div class="card">
        <div class="card-header">
          <div>
            <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
              <h3 style="margin:0;">${esc(d.title)}</h3>
              ${d.is_sealed ? `<span class="sealed-stamp">🔒 已翻篇</span>` : ""}
            </div>
            <div class="muted" style="font-size:12px;margin-top:3px;">分类：${esc(d.category)} · 当前登录身份：${esc(state.user.display_name)} (${esc(SIDE_LABEL[state.user.party_side] || state.user.party_side)})</div>
          </div>
          <div class="btn-group">
            ${!d.is_sealed ? `<button class="btn btn-secondary btn-sm" onclick="window.__homeos.editDispute()" type="button">编辑边界/状态</button>` : ""}
            <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteDispute(${d.id})" type="button">删除</button>
          </div>
        </div>
        <div style="font-size:13px;margin-bottom:6px;"><strong>背景：</strong>${esc(d.summary || "无")}</div>
        <div class="notice" style="font-size:12px;"><strong>预设家庭边界规则：</strong>${esc(d.boundary_rules || "尚未设定（建议明确事前约定红线，有助于 AI 精准裁判）")}</div>
      </div>

      <div class="card">
        <div class="card-header">
          <h3>双方道理与证据陈列（各账号仅可编辑本人陈述）</h3>
          ${!d.is_sealed ? `<button class="btn btn-primary btn-sm" onclick="window.__homeos.openArgModal(null)" type="button">+ 添加我的道理</button>` : ""}
        </div>
        <div class="two-col-grid" style="margin-bottom:0;">
          <div>
            <h4 style="margin:0 0 8px;color:var(--accent);">${esc(d.side_a_label)}（${sideAArgs.length} 条）</h4>
            ${renderArgList(sideAArgs)}
          </div>
          <div>
            <h4 style="margin:0 0 8px;color:var(--gold);">${esc(d.side_b_label)}（${sideBArgs.length} 条）</h4>
            ${renderArgList(sideBArgs)}
          </div>
        </div>
      </div>

      <div class="card">
        <div class="card-header">
          <h3>AI 五步边界裁决（拒绝 50/50 和稀泥）</h3>
          <div class="btn-group">
            <select id="ai-profile-select" style="width:auto;">
              <option value="auto">智能默认（默认大模型优先）</option>
              ${(state.llmProfiles || []).map((p) => `<option value="profile:${p.id}" ${p.is_default ? "selected" : ""}>${p.is_default ? "★ " : ""}${esc(p.name)} · ${esc(p.model_name)}</option>`).join("")}
              <option value="rules">内置五步边界规则引擎</option>
            </select>
            <button class="btn btn-primary btn-sm" onclick="window.__homeos.runAdjudicate()" type="button">发起 AI 分步裁决</button>
          </div>
        </div>
        ${rulingHtml}
      </div>

      ${closureCardHtml}

      <div class="card">
        <div class="card-header">
          <h3>事后进展追踪与复盘反思</h3>
          <button class="btn btn-secondary btn-sm" onclick="window.__homeos.openReflectionModal()" type="button">+ 补充进展 / 反思</button>
        </div>
        ${reflHtml}
      </div>
    `;
  }

  function renderRulingBlock(r, d, allRulings) {
    const verdictBadge = {
      accepted: `<span class="badge ok">采信</span>`,
      partial: `<span class="badge warn">部分采信</span>`,
      rejected: `<span class="badge danger">驳回</span>`,
    };
    const checkBadge = {
      compliant: `<span class="badge ok">合规</span>`,
      tense: `<span class="badge warn">紧绷/待补</span>`,
      breached: `<span class="badge danger">越界/失衡</span>`,
    };
    const roundTabs = allRulings.length > 1
      ? `<div class="btn-group" style="margin-bottom:10px;">${allRulings
          .map((item, idx) => `<button type="button" class="btn btn-sm ${idx === state.activeRulingIdx ? "btn-primary" : "btn-ghost"}" onclick="window.__homeos.selectRulingRound(${idx})">第 ${item.round_no} 轮 (${item.engine})</button>`)
          .join("")}</div>`
      : "";

    const winnerLabel = r.primary_supported_side === "side_a" ? d.side_a_label : d.side_b_label;
    return `
      ${roundTabs}
      <div class="muted" style="font-size:12px;margin-bottom:8px;">第 ${r.round_no} 轮裁决 · 引擎：${esc(r.engine)} (${esc(r.model_name)}) · 生成于 ${esc(r.created_at.slice(0, 19).replace("T", " "))}</div>

      <div class="step-box">
        <div class="step-title">第 1 步 · 事实与情绪剥离</div>
        <div style="font-size:12px;"><strong>核心分歧：</strong>${esc(r.step1_facts_emotions.core_conflict)}</div>
        <div style="font-size:12px;margin-top:4px;"><strong>${esc(d.side_a_label)}客观要素：</strong>${esc((r.step1_facts_emotions.side_a_facts || []).join("；") || "无")}</div>
        <div style="font-size:12px;margin-top:2px;"><strong>${esc(d.side_b_label)}客观要素：</strong>${esc((r.step1_facts_emotions.side_b_facts || []).join("；") || "无")}</div>
        <div style="font-size:12px;margin-top:2px;color:var(--gold);"><strong>情绪表达/待举证：</strong>${esc((r.step1_facts_emotions.emotional_or_unverified || []).join("；") || "无")}</div>
      </div>

      <div class="step-box">
        <div class="step-title">第 2 步 · 边界规则逐项核验</div>
        ${(r.step2_boundary_checks || []).map((c) => `<div style="font-size:12px;margin-bottom:4px;">${checkBadge[c.status] || c.status} <strong>${esc(c.dimension)}</strong>（涉及：${esc(c.side_affected)}）— ${esc(c.detail)}</div>`).join("")}
      </div>

      <div class="step-box">
        <div class="step-title">第 3 步 · 逐条道理采信与驳回判定</div>
        <div class="table-wrap">
          <table class="data-table">
            <thead><tr><th>归属</th><th>论点</th><th>判定</th><th>裁定理由</th></tr></thead>
            <tbody>
              ${(r.step3_point_rulings || []).map((p) => `<tr><td>${esc(p.party_side === "side_a" ? d.side_a_label : d.side_b_label)}</td><td>${esc(p.title)}</td><td>${verdictBadge[p.verdict] || p.verdict}</td><td style="white-space:normal;">${esc(p.reason)}</td></tr>`).join("")}
            </tbody>
          </table>
        </div>
      </div>

      <div class="step-box" style="border-color:var(--accent);">
        <div class="step-title">第 4 步 · 明确是非比例与最终裁决（主支持：${esc(winnerLabel)}）</div>
        <div class="ratio-bar">
          <div class="ratio-a" style="width:${r.ratio_side_a}%">${esc(d.side_a_label)} ${r.ratio_side_a}%</div>
          <div class="ratio-b" style="width:${r.ratio_side_b}%">${esc(d.side_b_label)} ${r.ratio_side_b}%</div>
        </div>
        <div style="font-size:13px;font-weight:600;margin-bottom:4px;">${esc(r.decisive_verdict)}</div>
        <div class="muted" style="font-size:12px;"><strong>反和稀泥说明：</strong>${esc(r.anti_fence_sitting_note)}</div>
      </div>

      <div class="step-box">
        <div class="step-title">第 5 步 · 双方可执行动作与复盘日（${esc(r.review_date)}）</div>
        <div class="two-col-grid" style="margin-bottom:6px;">
          <div style="font-size:12px;"><strong>${esc(d.side_a_label)}行动：</strong><ul>${(r.action_items.side_a_actions || []).map((x) => `<li>${esc(x)}</li>`).join("")}</ul></div>
          <div style="font-size:12px;"><strong>${esc(d.side_b_label)}行动：</strong><ul>${(r.action_items.side_b_actions || []).map((x) => `<li>${esc(x)}</li>`).join("")}</ul></div>
        </div>
        <div style="font-size:12px;"><strong>长期规则沉淀建议：</strong>${esc(r.action_items.shared_rule_update)}</div>
      </div>
    `;
  }

  /* ---------------- Family Projects & Immutable History ---------------- */
  const PROJ_STATUS_LABEL = {
    planning: ["规划中", ""],
    in_progress: ["推进中", "warn"],
    paused: ["暂停", "danger"],
    completed: ["已完成", "ok"],
    archived: ["已归档", ""],
  };
  const UPD_TYPE_LABEL = { progress: "常规进展", milestone: "重要里程碑", blocker: "阻碍/风险", note: "备忘补充" };
  const SAT_LABEL = {
    satisfied: ["满意", "ok"],
    partially_satisfied: ["部分满意", "warn"],
    unsatisfied: ["不满意", "danger"],
  };
  const STANCE_LABEL = {
    approve: ["认可", "ok"],
    oppose: ["反对", "danger"],
    reserve: ["持保留意见", "warn"],
  };
  const RES_TARGET_LABEL = {
    result_progress: "针对效果 / 进度",
    plan_approach: "针对计划 / 思路",
    both: "效果与计划均有保留",
  };

  function renderReviewSummaryBadge(p) {
    if (!p.latest_review_stance) return `<span class="badge">待复核</span>`;
    const [stTxt, stCls] = STANCE_LABEL[p.latest_review_stance] || [p.latest_review_stance, ""];
    const [satTxt] = SAT_LABEL[p.latest_review_satisfaction] || [p.latest_review_satisfaction || "", ""];
    const targetTxt =
      p.latest_review_stance === "reserve" && p.latest_review_reservation_target
        ? `(${RES_TARGET_LABEL[p.latest_review_reservation_target] || p.latest_review_reservation_target})`
        : "";
    return `<span class="badge ${stCls}">${stTxt}${targetTxt} · ${satTxt}</span>`;
  }

  async function renderProjectsTab() {
    const [res, fam] = await Promise.all([
      api("/api/projects"),
      api("/api/family/members").catch(() => ({ members: [] })),
    ]);
    state.familyMembers = fam.members || [];
    state.projects = res.items || [];
    if (!state.projects.length) {
      state.activeProjectId = null;
      $("project-list").innerHTML = `<div class="card muted">暂无家庭项目，点击右上角「新建家庭项目」。</div>`;
      $("project-detail-pane").innerHTML = `<div class="card muted">创建家庭项目后，可明确指定负责人与复核人，追踪进度、提交复核立场与依据，并完整保留不可篡改历史。</div>`;
      return;
    }
    if (!state.activeProjectId || !state.projects.some((p) => p.id === state.activeProjectId)) {
      state.activeProjectId = state.projects[0].id;
    }
    $("project-list").innerHTML = state.projects
      .map((p) => {
        const [stTxt, stCls] = PROJ_STATUS_LABEL[p.status] || [p.status, ""];
        return `<button class="dispute-item ${p.id === state.activeProjectId ? "active" : ""}" onclick="window.__homeos.selectProject(${p.id})" type="button">
          <div style="display:flex;justify-content:space-between;gap:6px;margin-bottom:4px;">
            <strong>${esc(p.title)}</strong>
            <span class="badge ${stCls}">${stTxt}</span>
          </div>
          <div class="progress-track" style="margin:6px 0;"><div class="progress-fill" style="width:${Math.min(100, p.progress_pct)}%"></div></div>
          <div class="muted" style="font-size:11px;">负责：${esc(p.owner_name)} · 复核：${esc(p.reviewer_name || "未指定")} · 进度 ${p.progress_pct}%</div>
          <div style="margin-top:4px;display:flex;justify-content:space-between;align-items:center;gap:4px;">
            ${renderReviewSummaryBadge(p)}
            <span class="muted" style="font-size:11px;">进展 ${p.updates_count} · 复核 ${p.reviews_count || 0}</span>
          </div>
        </button>`;
      })
      .join("");
    await loadProjectDetail(state.activeProjectId);
  }

  async function loadProjectDetail(projectId) {
    const res = await api(`/api/projects/${projectId}`);
    state.activeProjectDetail = res;
    const p = res.project;
    const updates = res.updates || [];
    const reviews = res.reviews || [];
    const history = res.history || [];
    const [stTxt, stCls] = PROJ_STATUS_LABEL[p.status] || [p.status, ""];

    const updHtml = updates.length
      ? updates
          .map(
            (u) => {
              const um = memberByIdOrName(u.author_user_id, u.author_name);
              const uAv = renderAvatarHtml(um?.avatar, u.author_name, um?.gender, "avatar-xs");
              return `<div class="arg-card">
              <div style="display:flex;justify-content:space-between;gap:6px;align-items:center;">
                <div>
                  <span class="badge ok">${esc(UPD_TYPE_LABEL[u.update_type] || u.update_type)}</span>
                  <strong>${esc(u.title)}</strong>
                  <span class="badge">v${u.revision_no}</span>
                </div>
                <span class="badge">${u.progress_pct_snapshot}%</span>
              </div>
              <div style="font-size:13px;margin:6px 0;">${esc(u.content)}</div>
              <div style="display:flex;justify-content:space-between;align-items:center;font-size:11px;" class="muted">
                <span style="display:inline-flex;align-items:center;gap:5px;">${uAv}${esc(u.author_name)} (${esc(SIDE_LABEL[u.party_side] || u.party_side)}) · 更新于 ${esc(u.updated_at.slice(0, 19).replace("T", " "))}</span>
                ${u.can_edit ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.openProjectUpdateModal(${u.id})" type="button">修改提交内容</button>` : `<span>（他人提交只读）</span>`}
              </div>
            </div>`;
            }
          )
          .join("")
      : `<div class="muted">暂无进展记录，点击「追加进展」开始追踪。</div>`;

    const revHtml = reviews.length
      ? reviews
          .map((r) => {
            const [satTxt, satCls] = SAT_LABEL[r.satisfaction] || [r.satisfaction, ""];
            const [stanceTxt, stanceCls] = STANCE_LABEL[r.stance] || [r.stance, ""];
            const resTargetTxt = r.stance === "reserve" && r.reservation_target
              ? `<span class="badge warn">保留针对：${esc(RES_TARGET_LABEL[r.reservation_target] || r.reservation_target)}</span>`
              : "";
            const rm = memberByIdOrName(r.reviewer_user_id, r.reviewer_name);
            const rAv = renderAvatarHtml(rm?.avatar, r.reviewer_name, rm?.gender, "avatar-xs");
            return `<div class="arg-card">
              <div style="display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap;align-items:center;">
                <div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center;">
                  ${rAv}
                  <strong>复核人：${esc(r.reviewer_name)}</strong>
                  <span class="badge ${satCls}">满意度：${satTxt}</span>
                  <span class="badge ${stanceCls}">立场：${stanceTxt}</span>
                  ${resTargetTxt}
                  <span class="badge">v${r.revision_no}</span>
                </div>
                <span class="muted" style="font-size:11px;">核查进度 ${r.progress_pct_at_review}% · ${esc(r.updated_at.slice(0, 19).replace("T", " "))}</span>
              </div>
              <div style="font-size:13px;margin:8px 0 4px;"><strong>客观依据：</strong>${esc(r.evidence_basis)}</div>
              ${r.comment ? `<div style="font-size:12px;margin-bottom:6px;" class="muted"><strong>补充意见：</strong>${esc(r.comment)}</div>` : ""}
              <div style="display:flex;justify-content:flex-end;font-size:11px;" class="muted">
                ${r.can_edit ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.openProjectReviewModal(${r.id})" type="button">修订复核意见</button>` : `<span>（非本人复核只读）</span>`}
              </div>
            </div>`;
          })
          .join("")
      : `<div class="muted">暂未提交复核结论，请指定复核人根据进展客观依据发表「认可 / 反对 / 持保留意见」。</div>`;

    const histHtml = history.length
      ? history
          .map(
            (h) => `<div class="step-box" style="margin-bottom:6px;">
              <div style="display:flex;justify-content:space-between;gap:8px;font-size:12px;">
                <div><span class="badge">${esc(h.action)}</span> <strong>${esc(h.summary)}</strong></div>
                <span class="muted">${esc(h.created_at.slice(0, 19).replace("T", " "))}</span>
              </div>
              <div class="muted" style="font-size:11px;margin-top:3px;">操作人：${esc(h.actor_name)} · Hash: <code>${esc(h.entry_hash.slice(0, 16))}...</code></div>
              ${h.before_json ? `<div style="font-size:11px;margin-top:4px;color:var(--gold);"><strong>改前：</strong><code>${esc(h.before_json)}</code></div>` : ""}
              ${h.after_json ? `<div style="font-size:11px;margin-top:2px;color:var(--green);"><strong>改后：</strong><code>${esc(h.after_json)}</code></div>` : ""}
            </div>`
          )
          .join("")
      : `<div class="muted">暂无历史记录</div>`;

    const om = memberByIdOrName(p.owner_user_id, p.owner_name);
    const rvm = memberByIdOrName(p.reviewer_user_id, p.reviewer_name);
    $("project-detail-pane").innerHTML = `
      <div class="card">
        <div class="card-header">
          <div>
            <h3 style="margin:0;">${esc(p.title)}</h3>
            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;align-items:center;">
              <span class="badge ok" style="display:inline-flex;align-items:center;gap:4px;">${renderAvatarHtml(om?.avatar, p.owner_name, om?.gender, "avatar-xs")}负责人：${esc(p.owner_name)}</span>
              <span class="badge warn" style="display:inline-flex;align-items:center;gap:4px;">${p.reviewer_name ? renderAvatarHtml(rvm?.avatar, p.reviewer_name, rvm?.gender, "avatar-xs") : ""}复核人：${esc(p.reviewer_name || "任意成员(未专人锁定)")}</span>
              <span class="badge">${esc(p.category)} · 目标日 ${esc(p.target_date || "未设")}</span>
            </div>
          </div>
          <div class="btn-group">
            <span class="badge ${stCls}">${stTxt} (${p.progress_pct}%)</span>
            <button class="btn btn-secondary btn-sm" onclick="window.__homeos.openProjectModal(true)" type="button">编辑分工与进度</button>
          </div>
        </div>
        <div class="progress-track"><div class="progress-fill" style="width:${Math.min(100, p.progress_pct)}%"></div></div>
        <div style="font-size:13px;margin-top:6px;">${esc(p.description || "暂无详细说明")}</div>
      </div>

      <div class="card">
        <div class="card-header">
          <h3>复核人评价、依据与立场</h3>
          ${res.can_review ? `<button class="btn btn-primary btn-sm" onclick="window.__homeos.openProjectReviewModal(null)" type="button">+ 提交复核意见</button>` : `<span class="badge">仅指定复核人(${esc(p.reviewer_name)})可提交</span>`}
        </div>
        ${revHtml}
      </div>

      <div class="card">
        <div class="card-header">
          <h3>项目进展与提交内容（本人条目可修订）</h3>
          <button class="btn btn-primary btn-sm" onclick="window.__homeos.openProjectUpdateModal(null)" type="button">+ 追加进展</button>
        </div>
        ${updHtml}
      </div>

      <div class="card">
        <div class="card-header">
          <h3>本项目不可篡改历史记录（只读防删除防篡改）</h3>
          <span class="badge ok">SQLite 触发器 + SHA-256 链保护</span>
        </div>
        ${histHtml}
      </div>
    `;
  }

  function openProjectModal(isEdit = false) {
    const existing = isEdit ? state.activeProjectDetail?.project : null;
    const memberOpts = (selectedId) =>
      `<option value="">-- 手动填写或公用角色 --</option>` +
      (state.familyMembers || [])
        .map((m) => `<option value="${m.id}" ${Number(selectedId) === m.id ? "selected" : ""}>${esc(m.display_name)} (${esc(m.username)})</option>`)
        .join("");

    openModal(existing ? "修改项目内容、分工与进度" : "新建家庭项目（区分负责人与复核人）",
      `<div class="field-row"><label>项目名称</label><input id="m-pj-title" required value="${esc(existing?.title || "")}" placeholder="如：客厅儿童学习角改造" /></div>
       <div class="field-row"><label>类别</label><input id="m-pj-cat" required value="${esc(existing?.category || "居家建设")}" /></div>
       <div class="field-row"><label>状态</label><select id="m-pj-st">${Object.entries(PROJ_STATUS_LABEL).map(([k, [v]]) => `<option value="${k}" ${existing?.status === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>当前进度(%)</label><input id="m-pj-pct" type="number" min="0" max="100" required value="${existing?.progress_pct ?? 0}" /></div>
       <div class="field-row"><label>负责人账号</label><select id="m-pj-owner-id">${memberOpts(existing?.owner_user_id)}</select></div>
       <div class="field-row"><label>负责人名称</label><input id="m-pj-owner" value="${esc(existing?.owner_name || state.user.display_name)}" /></div>
       <div class="field-row"><label>复核人账号</label><select id="m-pj-rev-id">${memberOpts(existing?.reviewer_user_id)}</select></div>
       <div class="field-row"><label>复核人名称</label><input id="m-pj-rev" value="${esc(existing?.reviewer_name || "")}" placeholder="选定账号则仅该复核人可提交评价" /></div>
       <div class="field-row"><label>目标日期</label><input id="m-pj-date" type="date" value="${esc(existing?.target_date || "")}" /></div>
       <div class="field-row"><label>项目说明</label><textarea id="m-pj-desc" rows="3">${esc(existing?.description || "")}</textarea></div>`,
      async () => {
        const oid = $("m-pj-owner-id").value ? Number($("m-pj-owner-id").value) : null;
        const rid = $("m-pj-rev-id").value ? Number($("m-pj-rev-id").value) : null;
        const p = {
          title: $("m-pj-title").value.trim(),
          category: $("m-pj-cat").value.trim(),
          status: $("m-pj-st").value,
          progress_pct: Number($("m-pj-pct").value || 0),
          owner_user_id: oid,
          owner_name: $("m-pj-owner").value.trim(),
          reviewer_user_id: rid,
          reviewer_name: $("m-pj-rev").value.trim(),
          target_date: $("m-pj-date").value,
          description: $("m-pj-desc").value.trim(),
        };
        if (existing) {
          await api(`/api/projects/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
          showToast("项目已更新并记入不可篡改历史");
        } else {
          const r = await api("/api/projects", { method: "POST", body: JSON.stringify(p) });
          state.activeProjectId = r.id;
          showToast("家庭项目已创建");
        }
        await renderProjectsTab();
      });

    $("m-pj-owner-id").onchange = () => {
      const m = (state.familyMembers || []).find((x) => x.id === Number($("m-pj-owner-id").value));
      if (m) $("m-pj-owner").value = m.display_name;
    };
    $("m-pj-rev-id").onchange = () => {
      const m = (state.familyMembers || []).find((x) => x.id === Number($("m-pj-rev-id").value));
      if (m) $("m-pj-rev").value = m.display_name;
    };
  }

  function openProjectReviewModal(reviewId = null) {
    const existing = reviewId ? (state.activeProjectDetail?.reviews || []).find((r) => r.id === reviewId) : null;
    const curPct = state.activeProjectDetail?.project?.progress_pct ?? 0;
    const curStance = existing?.stance || "approve";
    openModal(existing ? "修订复核意见（改前记录永久保留）" : "提交项目复核意见",
      `<div class="field-row"><label>核查时进度(%)</label><input id="m-pr-pct" type="number" min="0" max="100" required value="${existing ? existing.progress_pct_at_review : curPct}" /></div>
       <div class="field-row"><label>复核人满意度</label><select id="m-pr-sat">${Object.entries(SAT_LABEL).map(([k, [v]]) => `<option value="${k}" ${existing?.satisfaction === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>复核立场</label><select id="m-pr-stance">${Object.entries(STANCE_LABEL).map(([k, [v]]) => `<option value="${k}" ${curStance === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row ${curStance === "reserve" ? "" : "hidden"}" id="m-pr-res-row"><label>保留意见针对维度</label><select id="m-pr-target"><option value="result_progress" ${existing?.reservation_target === "result_progress" ? "selected" : ""}>针对实际效果 / 当前进度</option><option value="plan_approach" ${existing?.reservation_target === "plan_approach" ? "selected" : ""}>针对推进计划 / 实施思路</option><option value="both" ${existing?.reservation_target === "both" ? "selected" : ""}>对效果进度与计划思路均有保留</option></select></div>
       <div class="field-row"><label>客观依据（必填）</label><textarea id="m-pr-basis" rows="3" required placeholder="写出支撑评价的账单、验收事实或契约条文">${esc(existing?.evidence_basis || "")}</textarea></div>
       <div class="field-row"><label>补充意见/改进建议</label><textarea id="m-pr-comment" rows="3" placeholder="如：效果达标但后续思路需微调">${esc(existing?.comment || "")}</textarea></div>`,
      async () => {
        const stance = $("m-pr-stance").value;
        const p = {
          progress_pct_at_review: Number($("m-pr-pct").value || 0),
          satisfaction: $("m-pr-sat").value,
          stance,
          reservation_target: stance === "reserve" ? $("m-pr-target").value : "",
          evidence_basis: $("m-pr-basis").value.trim(),
          comment: $("m-pr-comment").value.trim(),
        };
        if (existing) {
          await api(`/api/projects/${state.activeProjectId}/reviews/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
          showToast("复核意见已修订并记入不可篡改历史");
        } else {
          await api(`/api/projects/${state.activeProjectId}/reviews`, { method: "POST", body: JSON.stringify(p) });
          showToast("复核意见已提交");
        }
        await renderProjectsTab();
      });

    $("m-pr-stance").onchange = () => {
      $("m-pr-res-row").classList.toggle("hidden", $("m-pr-stance").value !== "reserve");
    };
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

  /* ---------------- Decisions & Resources ---------------- */
  async function renderDecisionsTab() {
    const [dRes, rRes] = await Promise.all([api("/api/decisions"), api("/api/resources")]);
    state.decisions = dRes.items || [];
    state.resources = rRes.items || [];
    const stLabel = { pending: "待决策", approved: "已通过", rejected: "已否决", archived: "已归档" };
    const stCls = { pending: "warn", approved: "ok", rejected: "danger", archived: "" };
    $("decisions-grid").innerHTML = state.decisions.length
      ? state.decisions.map((d) => `<div class="card"><div class="card-header"><strong>${esc(d.title)}</strong><span class="badge ${stCls[d.status] || ""}">${stLabel[d.status] || d.status}</span></div><div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:8px;"><span class="badge">加权分 ${d.weighted_score}</span><span class="badge">${esc(d.category)}</span><span class="badge">预算 ¥${fmtCents(d.estimated_cost_cents)}</span></div><div class="muted" style="font-size:12px;">影响 ${d.score_impact}/10 · 风险 ${d.score_risk}/10 · 紧迫 ${d.score_urgency}/10</div><div style="font-size:12px;margin-top:6px;"><strong>利：</strong>${esc(d.pros || "-")}</div><div style="font-size:12px;"><strong>弊：</strong>${esc(d.cons || "-")}</div><div style="font-size:12px;margin-bottom:10px;"><strong>结论：</strong>${esc(d.conclusion || "-")}</div><div class="btn-group"><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editDecision(${d.id})" type="button">编辑</button><button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteDecision(${d.id})" type="button">删除</button></div></div>`).join("")
      : `<div class="card muted">暂无家庭决策事项</div>`;

    $("resources-tbody").innerHTML = state.resources.length
      ? state.resources.map((r) => `<tr><td><strong>${esc(r.name)}</strong></td><td>${esc(r.resource_type)}</td><td>${esc(r.owner_label)}</td><td class="num">¥${fmtCents(r.valuation_cents)}</td><td class="num">¥${fmtCents(r.renewal_cost_cents)}</td><td>${r.expires_on ? (r.expiring_soon ? `<span class="badge ${r.days_until_expiry <= 15 ? "danger" : "warn"}">${esc(r.expires_on)} (${r.days_until_expiry}天)</span>` : esc(r.expires_on)) : "-"}</td><td>${esc(r.location_hint || r.note || "-")}</td><td><button class="btn btn-ghost btn-sm" onclick="window.__homeos.editResource(${r.id})" type="button">编辑</button> <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteResource(${r.id})" type="button">删除</button></td></tr>`).join("")
      : `<tr><td colspan="8" class="muted">暂无家庭资源登记</td></tr>`;
  }

  /* ---------------- Settings & Family Members & Diagnostics ---------------- */
  async function renderSettings() {
    const [res, fam, llmRes] = await Promise.all([
      api("/api/settings"),
      api("/api/family/members"),
      api("/api/llm/profiles"),
    ]);
    state.settings = res.settings || {};
    state.familyMembers = fam.members || [];
    state.llmProfiles = llmRes.items || [];
    $("set-family-name").value = state.settings.family_name || "家庭财富与决策中心";
    $("set-usd-cny").value = state.settings.fx_usd_cny || "7.20";
    $("set-hkd-cny").value = state.settings.fx_hkd_cny || "0.92";
    $("active-origin-text").textContent = window.location.origin;

    const activeP = state.llmProfiles.find((p) => p.is_default);
    $("active-llm-badge").textContent = activeP
      ? `默认：${activeP.name} (${activeP.model_name})`
      : res.ai_api_key_configured
      ? `兼容旧配置 (${state.settings.ai_model || "未命名"})`
      : "未启用外接LLM(走内置引擎)";
    $("active-llm-badge").className = `badge ${activeP || res.ai_api_key_configured ? "ok" : ""}`;

    $("llm-profiles-box").innerHTML = state.llmProfiles.length
      ? state.llmProfiles
          .map(
            (p) => `<div class="arg-card" style="${p.is_default ? "border-color:var(--accent);" : ""}">
              <div style="display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap;align-items:center;">
                <div>
                  <strong>${esc(p.name)}</strong>
                  <span class="badge">${esc(PROVIDER_LABEL[p.provider] || p.provider)}</span>
                  <span class="badge">${esc(p.model_name)}</span>
                  ${p.is_default ? `<span class="badge ok">当前默认</span>` : ""}
                </div>
                <span class="muted" style="font-size:11px;">Key: ${p.api_key_configured ? esc(p.api_key_hint) : "未填"}</span>
              </div>
              <div class="muted" style="font-size:11px;margin:4px 0;">${esc(p.base_url)} · T=${p.temperature}</div>
              <div class="btn-group">
                ${p.is_default ? "" : `<button class="btn btn-primary btn-sm" onclick="window.__homeos.activateLlmProfile(${p.id})" type="button">设为默认并切换</button>`}
                <button class="btn btn-secondary btn-sm" onclick="window.__homeos.testLlmProfile(${p.id})" type="button">测试连通</button>
                <button class="btn btn-ghost btn-sm" onclick="window.__homeos.openLlmProfileModal(${p.id})" type="button">编辑</button>
                <button class="btn btn-danger btn-sm" onclick="window.__homeos.deleteLlmProfile(${p.id})" type="button">删除</button>
              </div>
            </div>`
          )
          .join("")
      : `<div class="muted" style="font-size:13px;">尚未添加大模型配置，点击右上角「+ 添加大模型」即可录入多套模型（如 DeepSeek、GPT、Claude、Gemini 等）随时切换。</div>`;

    $("family-invite-badge").textContent = fam.invite_code ? `邀请码：${fam.invite_code}` : "普通成员";
    const rows = state.familyMembers
      .map(
        (m) => `<tr>
          <td><div style="display:flex;align-items:center;gap:8px;">${renderAvatarHtml(m.avatar, m.display_name, m.gender, "avatar-sm")}<div><strong>${esc(m.display_name)}</strong><div>${renderGenderBadge(m.gender)}</div></div></div></td>
          <td><code>${esc(m.username)}</code></td>
          <td><span class="badge">${esc(SIDE_LABEL[m.party_side] || m.party_side)}</span></td>
          <td>${m.is_admin ? "管理员" : "成员"}</td>
          <td>${state.user.is_admin || m.username === state.user.username ? `<button class="btn btn-ghost btn-sm" onclick="window.__homeos.openEditMemberModal(${m.id})" type="button">编辑头像/资料</button>` : ""}</td>
        </tr>`
      )
      .join("");
    const adminTools = state.user.is_admin
      ? `<div class="btn-group">
          <button class="btn btn-primary btn-sm" onclick="window.__homeos.openCreateMemberModal()" type="button">+ 直接为伴侣开独立账号</button>
          <button class="btn btn-secondary btn-sm" onclick="window.__homeos.rotateInviteCode()" type="button">刷新邀请码</button>
        </div>`
      : `<div class="muted" style="font-size:12px;">当前家庭共 ${state.familyMembers.length} 个独立账号共享同一账本与争议库。</div>`;
    $("family-members-box").innerHTML = `
      <div class="table-wrap"><table class="data-table"><thead><tr><th>成员 / 性别</th><th>账号名</th><th>争议方</th><th>角色</th><th>操作</th></tr></thead><tbody>${rows}</tbody></table></div>
      ${adminTools}
    `;
  }

  function openLlmProfileModal(profileId = null) {
    const existing = profileId ? (state.llmProfiles || []).find((p) => p.id === profileId) : null;
    openModal(existing ? "编辑大模型配置" : "添加大模型配置",
      `${existing ? "" : `<div class="field-row"><label>快捷预设</label><select id="m-llm-preset"><option value="">-- 选择常用模型一键填充 --</option>${Object.entries(LLM_PRESETS).map(([k, v]) => `<option value="${k}">${esc(v.name)} (${esc(v.model_name)})</option>`).join("")}</select></div>`}
       <div class="field-row"><label>显示名称</label><input id="m-llm-name" required value="${esc(existing?.name || "")}" placeholder="如：DeepSeek V3 裁判" /></div>
       <div class="field-row"><label>协议类型</label><select id="m-llm-provider">${Object.entries(PROVIDER_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.provider === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>API Base URL</label><input id="m-llm-url" type="url" required value="${esc(existing?.base_url || "https://api.openai.com/v1")}" /></div>
       <div class="field-row"><label>模型 ID</label><input id="m-llm-model" required value="${esc(existing?.model_name || "gpt-4o-mini")}" /></div>
       <div class="field-row"><label>API Key</label><input id="m-llm-key" type="password" ${existing ? "" : "required"} placeholder="${existing ? "留空保持原密钥不变" : "填入该模型的 API Key"}" /></div>
       <div class="field-row"><label>温度 (0~2)</label><input id="m-llm-temp" type="number" step="0.1" min="0" max="2" value="${existing?.temperature ?? 0.2}" /></div>
       <div class="field-row"><label>设为默认</label><select id="m-llm-def"><option value="true" ${existing?.is_default ? "selected" : ""}>是（立即切换为此模型）</option><option value="false" ${!existing?.is_default ? "selected" : ""}>否（仅保存备选）</option></select></div>`,
      async () => {
        const keyVal = $("m-llm-key").value.trim();
        const p = {
          name: $("m-llm-name").value.trim(),
          provider: $("m-llm-provider").value,
          base_url: $("m-llm-url").value.trim(),
          model_name: $("m-llm-model").value.trim(),
          api_key: keyVal || null,
          temperature: Number($("m-llm-temp").value || 0.2),
          is_default: $("m-llm-def").value === "true",
        };
        if (existing) {
          await api(`/api/llm/profiles/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
          showToast("模型配置已更新");
        } else {
          await api("/api/llm/profiles", { method: "POST", body: JSON.stringify(p) });
          showToast("大模型配置已添加");
        }
        await renderSettings();
      });

    if ($("m-llm-preset")) {
      $("m-llm-preset").onchange = () => {
        const pre = LLM_PRESETS[$("m-llm-preset").value];
        if (!pre) return;
        $("m-llm-name").value = pre.name;
        $("m-llm-provider").value = pre.provider;
        $("m-llm-url").value = pre.base_url;
        $("m-llm-model").value = pre.model_name;
      };
    }
  }

  async function renderDiagnostics() {
    const [ver, health, status, logs] = await Promise.all([api("/api/version"), api("/healthz"), api("/api/status"), api("/api/logs")]);
    $("diag-status-pre").textContent = JSON.stringify({ healthz: health, version: ver, status }, null, 2);
    $("diag-logs-pre").textContent = (logs.logs || []).join("\n") || "(暂无日志)";
  }

  /* ---------------- Modals ---------------- */
  function openModal(title, html, onSubmit) {
    $("modal-title").textContent = title;
    $("modal-body").innerHTML = html;
    $("modal-error").classList.add("hidden");
    $("modal-form").onsubmit = async (ev) => {
      ev.preventDefault();
      $("modal-error").classList.add("hidden");
      try {
        await onSubmit();
        $("modal-dialog").close();
      } catch (err) {
        $("modal-error").textContent = err.message;
        $("modal-error").classList.remove("hidden");
      }
    };
    $("modal-dialog").showModal();
  }

  function openAccountModal(existing = null) {
    openModal(existing ? "编辑账户" : "新增账户",
      `<div class="field-row"><label>账户名称</label><input id="m-acc-name" required value="${esc(existing?.name || "")}" /></div>
       <div class="field-row"><label>账户类型</label><select id="m-acc-type">${Object.entries(ACCOUNT_TYPE_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.account_type === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>币种</label><select id="m-acc-cur">${["CNY","USD","HKD"].map((c) => `<option value="${c}" ${existing?.currency === c ? "selected" : ""}>${c}</option>`).join("")}</select></div>
       <div class="field-row"><label>当前金额(元)</label><input id="m-acc-bal" type="number" step="0.01" required value="${existing ? (existing.balance_cents / 100).toFixed(2) : "0.00"}" /></div>
       <div class="field-row"><label>机构</label><input id="m-acc-inst" value="${esc(existing?.institution || "")}" /></div>
       <div class="field-row"><label>备注</label><input id="m-acc-note" value="${esc(existing?.note || "")}" /></div>`,
      async () => {
        const p = { name: $("m-acc-name").value.trim(), account_type: $("m-acc-type").value, currency: $("m-acc-cur").value, balance_cents: Math.round(Number($("m-acc-bal").value || 0) * 100), institution: $("m-acc-inst").value.trim(), note: $("m-acc-note").value.trim() };
        await api(existing ? `/api/finance/accounts/${existing.id}` : "/api/finance/accounts", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
        showToast("账户已保存");
        await renderFinance();
      });
  }

  function openTxModal() {
    if (!state.accounts.length) { showToast("请先创建资金账户", true); return; }
    const accOpts = state.accounts.map((a) => `<option value="${a.id}">${esc(a.name)}</option>`).join("");
    openModal("记一笔收支 / 转账",
      `<div class="field-row"><label>交易类型</label><select id="m-tx-type"><option value="expense">支出</option><option value="income">收入</option><option value="transfer">转账</option></select></div>
       <div class="field-row"><label>资金账户</label><select id="m-tx-acc">${accOpts}</select></div>
       <div class="field-row hidden" id="m-tx-to-row"><label>转入账户</label><select id="m-tx-to">${accOpts}</select></div>
       <div class="field-row"><label>分类</label><input id="m-tx-cat" required value="餐饮买菜" /></div>
       <div class="field-row"><label>金额(元)</label><input id="m-tx-amt" type="number" step="0.01" min="0.01" required /></div>
       <div class="field-row"><label>日期</label><input id="m-tx-date" type="date" required value="${todayStr()}" /></div>
       <div class="field-row"><label>商户</label><input id="m-tx-merch" /></div>
       <div class="field-row"><label>备注</label><input id="m-tx-note" /></div>`,
      async () => {
        const type = $("m-tx-type").value;
        await api("/api/finance/transactions", { method: "POST", body: JSON.stringify({ account_id: Number($("m-tx-acc").value), transfer_to_account_id: type === "transfer" ? Number($("m-tx-to").value) : null, tx_type: type, category: $("m-tx-cat").value.trim(), amount_cents: Math.round(Number($("m-tx-amt").value || 0) * 100), occurred_on: $("m-tx-date").value, merchant: $("m-tx-merch").value.trim(), note: $("m-tx-note").value.trim() }) });
        showToast("流水已入账");
        await renderFinance();
      });
    $("m-tx-type").onchange = () => $("m-tx-to-row").classList.toggle("hidden", $("m-tx-type").value !== "transfer");
  }

  function openBudgetModal() {
    openModal("设置月度分类预算",
      `<div class="field-row"><label>月份</label><input id="m-bg-m" type="month" required value="${$("budget-month").value || monthStr()}" /></div>
       <div class="field-row"><label>支出分类</label><input id="m-bg-c" required /></div>
       <div class="field-row"><label>限额(元)</label><input id="m-bg-l" type="number" min="1" required value="3000" /></div>`,
      async () => {
        await api("/api/finance/budgets", { method: "POST", body: JSON.stringify({ month: $("m-bg-m").value, category: $("m-bg-c").value.trim(), limit_cents: Math.round(Number($("m-bg-l").value) * 100), note: "" }) });
        showToast("预算已保存");
        await loadBudgets();
      });
  }

  function openHoldingModal(existing = null) {
    openModal(existing ? "编辑持仓" : "新增持仓",
      `<div class="field-row"><label>代码</label><input id="m-h-sym" required value="${esc(existing?.symbol || "")}" /></div>
       <div class="field-row"><label>名称</label><input id="m-h-name" required value="${esc(existing?.name || "")}" /></div>
       <div class="field-row"><label>大类</label><select id="m-h-cls">${Object.entries(CLASS_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.asset_class === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>市场</label><input id="m-h-mkt" value="${esc(existing?.market || "A-SHARE")}" /></div>
       <div class="field-row"><label>币种</label><select id="m-h-cur">${["CNY","USD","HKD"].map((c) => `<option value="${c}" ${existing?.currency === c ? "selected" : ""}>${c}</option>`).join("")}</select></div>
       <div class="field-row"><label>数量</label><input id="m-h-qty" type="number" step="0.0001" required value="${existing?.quantity ?? 0}" /></div>
       <div class="field-row"><label>均价</label><input id="m-h-avg" type="number" step="0.0001" required value="${existing?.avg_cost ?? 0}" /></div>
       <div class="field-row"><label>现价</label><input id="m-h-curp" type="number" step="0.0001" required value="${existing?.current_price ?? 0}" /></div>`,
      async () => {
        const p = { symbol: $("m-h-sym").value.trim(), name: $("m-h-name").value.trim(), asset_class: $("m-h-cls").value, market: $("m-h-mkt").value.trim(), currency: $("m-h-cur").value, quantity: Number($("m-h-qty").value), avg_cost: Number($("m-h-avg").value), current_price: Number($("m-h-curp").value), note: "" };
        await api(existing ? `/api/invest/holdings/${existing.id}` : "/api/invest/holdings", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
        showToast("持仓已保存");
        await renderInvest();
      });
  }

  function openTradeModal() {
    if (!state.holdings.length) { showToast("请先添加持仓标的", true); return; }
    const opts = state.holdings.map((h) => `<option value="${h.id}">${esc(h.symbol)} ${esc(h.name)}</option>`).join("");
    openModal("记录交易 / 分红",
      `<div class="field-row"><label>标的</label><select id="m-tr-h">${opts}</select></div>
       <div class="field-row"><label>方向</label><select id="m-tr-side"><option value="buy">买入</option><option value="sell">卖出</option><option value="dividend">分红</option></select></div>
       <div class="field-row"><label>数量</label><input id="m-tr-qty" type="number" step="0.0001" required value="100" /></div>
       <div class="field-row"><label>价格</label><input id="m-tr-price" type="number" step="0.0001" required /></div>
       <div class="field-row"><label>手续费</label><input id="m-tr-fee" type="number" step="0.01" value="0" /></div>
       <div class="field-row"><label>日期</label><input id="m-tr-date" type="date" required value="${todayStr()}" /></div>`,
      async () => {
        await api("/api/invest/trades", { method: "POST", body: JSON.stringify({ holding_id: Number($("m-tr-h").value), side: $("m-tr-side").value, quantity: Number($("m-tr-qty").value), price: Number($("m-tr-price").value), fee: Number($("m-tr-fee").value), traded_on: $("m-tr-date").value, note: "" }) });
        showToast("交易已记录");
        await renderInvest();
      });
  }

  function openDisputeModal(existing = null) {
    openModal(existing ? "编辑争议与边界规则" : "发起新争议事项",
      `<div class="field-row"><label>争议主题</label><input id="m-dp-title" required value="${esc(existing?.title || "")}" placeholder="如：是否给老人置换大房子 / 家务分工冲突" /></div>
       <div class="field-row"><label>分类</label><input id="m-dp-cat" required value="${esc(existing?.category || "财务规则")}" /></div>
       <div class="field-row"><label>状态</label><select id="m-dp-status">${[["open","待裁决"],["ruled","已裁决跟踪"],["resolved","已解决"],["archived","已归档"]].map(([k,v]) => `<option value="${k}" ${existing?.status === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>甲方称呼</label><input id="m-dp-sa" required value="${esc(existing?.side_a_label || "甲方")}" /></div>
       <div class="field-row"><label>乙方称呼</label><input id="m-dp-sb" required value="${esc(existing?.side_b_label || "乙方")}" /></div>
       <div class="field-row"><label>双盲冷静期</label><label style="display:flex;align-items:center;gap:6px;font-weight:normal;"><input id="m-dp-blind" type="checkbox" ${existing ? (existing.blind_mode ? "checked" : "") : "checked"} /> 开启双盲陈述（各自写完点击亮牌前互不可见）</label></div>
       <div class="field-row"><label>争议背景</label><textarea id="m-dp-sum" rows="3" placeholder="客观交代发生了什么">${esc(existing?.summary || "")}</textarea></div>
       <div class="field-row"><label>预设边界规则</label><textarea id="m-dp-rules" rows="3" placeholder="双方此前达成的约定、金额红线、禁止事项等">${esc(existing?.boundary_rules || "")}</textarea></div>`,
      async () => {
        const p = {
          title: $("m-dp-title").value.trim(),
          category: $("m-dp-cat").value.trim(),
          status: $("m-dp-status").value,
          side_a_label: $("m-dp-sa").value.trim(),
          side_b_label: $("m-dp-sb").value.trim(),
          blind_mode: $("m-dp-blind").checked,
          summary: $("m-dp-sum").value.trim(),
          boundary_rules: $("m-dp-rules").value.trim(),
        };
        if (existing) {
          await api(`/api/disputes/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
          showToast("争议信息已更新");
        } else {
          const r = await api("/api/disputes", { method: "POST", body: JSON.stringify(p) });
          state.activeDisputeId = r.id;
          showToast("争议已建立，请双方用各自账号提交道理");
        }
        await renderDisputesTab();
      });
  }

  function openArgModal(existing = null) {
    if (state.activeDisputeDetail?.dispute?.is_sealed) {
      showToast("该争议已签字翻篇封存，禁止继续追加或修改旧论点", true);
      return;
    }
    const canChooseSide = state.user.party_side === "member" && !existing;
    const fixedSideTxt = SIDE_LABEL[state.user.party_side] || state.user.party_side;
    const existingRefs = existing?.refs || [];
    let refCandidates = [];
    openModal(existing ? "修改我的道理" : "提交我的道理与证据",
      `${canChooseSide
        ? `<div class="field-row"><label>所属方</label><select id="m-arg-side"><option value="side_a">甲方</option><option value="side_b">乙方</option></select></div>`
        : `<div class="notice" style="font-size:12px;">当前账号 <strong>${esc(state.user.display_name)}</strong> 自动归属为【${esc(fixedSideTxt)}】，不可代对方发言。</div>`}
       <div class="field-row"><label>道理类型</label><select id="m-arg-type">${Object.entries(ARG_TYPE_LABEL).map(([k, v]) => `<option value="${k}" ${existing?.arg_type === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>论点标题</label><input id="m-arg-title" required value="${esc(existing?.title || "")}" placeholder="一句话概括核心依据" /></div>
       <div class="field-row"><label>表达模板</label><div class="template-bar">
         <button type="button" class="btn btn-ghost btn-sm" id="tpl-fact-btn">+ 客观事实</button>
         <button type="button" class="btn btn-ghost btn-sm" id="tpl-feel-btn">+ 感受与底线</button>
         <button type="button" class="btn btn-ghost btn-sm" id="tpl-rule-btn">+ 期望规则</button>
       </div></div>
       <div class="field-row"><label>具体依据</label><textarea id="m-arg-content" rows="4" required placeholder="尽量提供时间、金额、事前约定或客观后果">${esc(existing?.content || "")}</textarea></div>
       <div class="field-row"><label>引用站内证据</label><div id="m-arg-refs-box" class="ref-picker-box"><span class="muted" style="font-size:12px;">正在加载可引用账单/项目/契约...</span></div></div>
       <div class="field-row"><label>自评重要度</label><input id="m-arg-weight" type="number" min="1" max="5" value="${existing?.weight_claim ?? 4}" /></div>`,
      async () => {
        const checkedRefs = Array.from(document.querySelectorAll("#m-arg-refs-box input[type=checkbox]:checked"))
          .map((cb) => refCandidates[Number(cb.dataset.idx)])
          .filter(Boolean);
        const p = {
          party_side: canChooseSide ? $("m-arg-side").value : null,
          arg_type: $("m-arg-type").value,
          title: $("m-arg-title").value.trim(),
          content: $("m-arg-content").value.trim(),
          weight_claim: Number($("m-arg-weight").value || 3),
          refs: checkedRefs,
        };
        if (existing) {
          await api(`/api/disputes/${state.activeDisputeId}/arguments/${existing.id}`, { method: "PUT", body: JSON.stringify(p) });
          showToast("道理已更新");
        } else {
          await api(`/api/disputes/${state.activeDisputeId}/arguments`, { method: "POST", body: JSON.stringify(p) });
          showToast("道理已提交");
        }
        await renderDisputesTab();
      });
    const appendTpl = (txt) => {
      const el = $("m-arg-content");
      if (!el) return;
      el.value = el.value.trim() ? `${el.value.trim()}\n${txt}` : txt;
      el.focus();
    };
    if ($("tpl-fact-btn")) $("tpl-fact-btn").onclick = () => appendTpl("【客观事实】时间/金额/原委：");
    if ($("tpl-feel-btn")) $("tpl-feel-btn").onclick = () => appendTpl("【感受与底线】当这件事发生时我的感受与不可退让的底线：");
    if ($("tpl-rule-btn")) $("tpl-rule-btn").onclick = () => appendTpl("【期望规则】我希望今后遇到同类情况时双方按此执行：");
    api(`/api/disputes/ref-candidates?dispute_id=${state.activeDisputeId}`).then((cand) => {
      refCandidates = [
        ...(cand.transactions || []),
        ...(cand.projects || []),
        ...(cand.contracts || []),
        ...(cand.arguments || []),
      ];
      const box = $("m-arg-refs-box");
      if (!box) return;
      if (!refCandidates.length) {
        box.innerHTML = `<span class="muted" style="font-size:12px;">暂无可引用的站内流水、项目或契约</span>`;
        return;
      }
      box.innerHTML = refCandidates.map((r, idx) => {
        const isChecked = existingRefs.some((er) => er.kind === r.kind && Number(er.ref_id) === Number(r.ref_id));
        return `<label class="ref-picker-item"><input type="checkbox" data-idx="${idx}" ${isChecked ? "checked" : ""} /><span>${esc(r.label)}</span></label>`;
      }).join("");
    }).catch(() => {
      if ($("m-arg-refs-box")) $("m-arg-refs-box").innerHTML = `<span class="muted" style="font-size:12px;">加载引用候选失败</span>`;
    });
  }

  function openReflectionModal() {
    openModal("补充事后进展与反思",
      `<div class="field-row"><label>记录类型</label><select id="m-rf-type">${Object.entries(REFL_TYPE_LABEL).map(([k, v]) => `<option value="${k}">${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>发生日期</label><input id="m-rf-date" type="date" required value="${todayStr()}" /></div>
       <div class="field-row"><label>结果评分(1-5)</label><input id="m-rf-rate" type="number" min="1" max="5" required value="4" /></div>
       <div class="field-row"><label>进展与反思</label><textarea id="m-rf-content" rows="5" required placeholder="记录裁决后的执行情况、情绪变化、对方配合度及未来改进办法"></textarea></div>`,
      async () => {
        await api(`/api/disputes/${state.activeDisputeId}/reflections`, {
          method: "POST",
          body: JSON.stringify({
            entry_type: $("m-rf-type").value,
            happened_on: $("m-rf-date").value,
            outcome_rating: Number($("m-rf-rate").value || 3),
            content: $("m-rf-content").value.trim(),
          }),
        });
        showToast("已记录事后进展与反思");
        await loadDisputeDetail(state.activeDisputeId);
      });
  }

  function openDecisionModal(existing = null) {
    openModal(existing ? "编辑决策" : "新建决策提案",
      `<div class="field-row"><label>主题</label><input id="m-d-t" required value="${esc(existing?.title || "")}" /></div>
       <div class="field-row"><label>分类</label><input id="m-d-c" required value="${esc(existing?.category || "大额财务")}" /></div>
       <div class="field-row"><label>状态</label><select id="m-d-s">${[["pending","待决策"],["approved","已通过"],["rejected","已否决"],["archived","已归档"]].map(([k,v]) => `<option value="${k}" ${existing?.status === k ? "selected" : ""}>${v}</option>`).join("")}</select></div>
       <div class="field-row"><label>预算(元)</label><input id="m-d-cost" type="number" value="${existing ? (existing.estimated_cost_cents / 100).toFixed(0) : 0}" /></div>
       <div class="field-row"><label>影响(1-10)</label><input id="m-d-imp" type="number" min="1" max="10" value="${existing?.score_impact ?? 7}" /></div>
       <div class="field-row"><label>风险(1-10)</label><input id="m-d-rsk" type="number" min="1" max="10" value="${existing?.score_risk ?? 4}" /></div>
       <div class="field-row"><label>紧迫(1-10)</label><input id="m-d-urg" type="number" min="1" max="10" value="${existing?.score_urgency ?? 6}" /></div>
       <div class="field-row"><label>收益</label><textarea id="m-d-p" rows="2">${esc(existing?.pros || "")}</textarea></div>
       <div class="field-row"><label>风险</label><textarea id="m-d-n" rows="2">${esc(existing?.cons || "")}</textarea></div>
       <div class="field-row"><label>结论</label><textarea id="m-d-con" rows="2">${esc(existing?.conclusion || "")}</textarea></div>`,
      async () => {
        const p = { title: $("m-d-t").value.trim(), category: $("m-d-c").value.trim(), status: $("m-d-s").value, estimated_cost_cents: Math.round(Number($("m-d-cost").value) * 100), score_impact: Number($("m-d-imp").value), score_risk: Number($("m-d-rsk").value), score_urgency: Number($("m-d-urg").value), pros: $("m-d-p").value.trim(), cons: $("m-d-n").value.trim(), conclusion: $("m-d-con").value.trim(), review_date: "" };
        await api(existing ? `/api/decisions/${existing.id}` : "/api/decisions", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
        showToast("决策已保存");
        await renderDecisionsTab();
      });
  }

  function openResourceModal(existing = null) {
    openModal(existing ? "编辑资源" : "登记家庭资源",
      `<div class="field-row"><label>名称</label><input id="m-r-n" required value="${esc(existing?.name || "")}" /></div>
       <div class="field-row"><label>类别</label><input id="m-r-t" required value="${esc(existing?.resource_type || "保单")}" /></div>
       <div class="field-row"><label>归属</label><input id="m-r-o" value="${esc(existing?.owner_label || "家庭共有")}" /></div>
       <div class="field-row"><label>估值(元)</label><input id="m-r-v" type="number" value="${existing ? (existing.valuation_cents / 100).toFixed(0) : 0}" /></div>
       <div class="field-row"><label>续费(元)</label><input id="m-r-ren" type="number" value="${existing ? (existing.renewal_cost_cents / 100).toFixed(0) : 0}" /></div>
       <div class="field-row"><label>到期日</label><input id="m-r-exp" type="date" value="${esc(existing?.expires_on || "")}" /></div>
       <div class="field-row"><label>位置</label><input id="m-r-loc" value="${esc(existing?.location_hint || "")}" /></div>
       <div class="field-row"><label>备注</label><input id="m-r-note" value="${esc(existing?.note || "")}" /></div>`,
      async () => {
        const p = { name: $("m-r-n").value.trim(), resource_type: $("m-r-t").value.trim(), owner_label: $("m-r-o").value.trim(), valuation_cents: Math.round(Number($("m-r-v").value) * 100), renewal_cost_cents: Math.round(Number($("m-r-ren").value) * 100), expires_on: $("m-r-exp").value, location_hint: $("m-r-loc").value.trim(), note: $("m-r-note").value.trim() };
        await api(existing ? `/api/resources/${existing.id}` : "/api/resources", { method: existing ? "PUT" : "POST", body: JSON.stringify(p) });
        showToast("资源已保存");
        await renderDecisionsTab();
      });
  }

  window.__homeos = {
    editAccount: (id) => openAccountModal(state.accounts.find((a) => a.id === id)),
    deleteAccount: async (id) => { if (confirm("确认删除该账户？")) try { await api(`/api/finance/accounts/${id}`, { method: "DELETE" }); await renderFinance(); } catch (e) { showToast(e.message, true); } },
    deleteTx: async (id) => { if (confirm("确认删除流水？余额将自动回滚。")) try { await api(`/api/finance/transactions/${id}`, { method: "DELETE" }); await renderFinance(); } catch (e) { showToast(e.message, true); } },
    deleteBudget: async (id) => { try { await api(`/api/finance/budgets/${id}`, { method: "DELETE" }); await loadBudgets(); } catch (e) { showToast(e.message, true); } },
    editHolding: (id) => openHoldingModal(state.holdings.find((h) => h.id === id)),
    deleteHolding: async (id) => { if (confirm("确认删除该持仓？")) try { await api(`/api/invest/holdings/${id}`, { method: "DELETE" }); await renderInvest(); } catch (e) { showToast(e.message, true); } },
    deleteTrade: async (id) => { if (confirm("确认撤销交易？")) try { await api(`/api/invest/trades/${id}`, { method: "DELETE" }); await renderInvest(); } catch (e) { showToast(e.message, true); } },
    editDecision: (id) => openDecisionModal(state.decisions.find((d) => d.id === id)),
    deleteDecision: async (id) => { if (confirm("确认删除决策？")) try { await api(`/api/decisions/${id}`, { method: "DELETE" }); await renderDecisionsTab(); } catch (e) { showToast(e.message, true); } },
    editResource: (id) => openResourceModal(state.resources.find((r) => r.id === id)),
    deleteResource: async (id) => { if (confirm("确认删除资源？")) try { await api(`/api/resources/${id}`, { method: "DELETE" }); await renderDecisionsTab(); } catch (e) { showToast(e.message, true); } },
    selectDispute: (id) => { state.activeDisputeId = id; state.activeRulingIdx = 0; renderDisputesTab().catch((e) => showToast(e.message, true)); },
    selectProject: (id) => { state.activeProjectId = id; renderProjectsTab().catch((e) => showToast(e.message, true)); },
    openProjectModal,
    openProjectUpdateModal,
    openProjectReviewModal,
    openLlmProfileModal,
    activateLlmProfile: async (id) => {
      try {
        const r = await api(`/api/llm/profiles/${id}/activate`, { method: "POST" });
        showToast(`已切换默认大模型：${r.model_name}`);
        await renderSettings();
      } catch (e) { showToast(e.message, true); }
    },
    testLlmProfile: async (id) => {
      try {
        showToast("正在测试大模型连通性...");
        const r = await api(`/api/llm/profiles/${id}/test`, { method: "POST" });
        showToast(`连通成功 (${r.model_name}): ${r.reply}`);
      } catch (e) { showToast(e.message, true); }
    },
    deleteLlmProfile: async (id) => {
      if (confirm("确认删除此大模型配置？")) try {
        await api(`/api/llm/profiles/${id}`, { method: "DELETE" });
        showToast("大模型配置已删除");
        await renderSettings();
      } catch (e) { showToast(e.message, true); }
    },
    editDispute: () => openDisputeModal(state.activeDisputeDetail?.dispute),
    deleteDispute: async (id) => { if (confirm("确认删除该争议及其全部裁决记录？")) try { await api(`/api/disputes/${id}`, { method: "DELETE" }); state.activeDisputeId = null; await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    openArgModal,
    editArg: (argId) => openArgModal((state.activeDisputeDetail?.arguments || []).find((a) => a.id === argId)),
    deleteArg: async (argId) => { if (confirm("确认删除该条道理？")) try { await api(`/api/disputes/${state.activeDisputeId}/arguments/${argId}`, { method: "DELETE" }); await renderDisputesTab(); } catch (e) { showToast(e.message, true); } },
    openReflectionModal,
    deleteReflection: async (refId) => { if (confirm("确认删除该反思记录？")) try { await api(`/api/disputes/${state.activeDisputeId}/reflections/${refId}`, { method: "DELETE" }); await loadDisputeDetail(state.activeDisputeId); } catch (e) { showToast(e.message, true); } },
    markDisputeReady: async () => {
      try {
        const r = await api(`/api/disputes/${state.activeDisputeId}/ready`, { method: "POST" });
        showToast(r.blind_unlocked ? "双方均已亮牌，已解锁全部陈述！" : "已标记整理完毕，等待另一方亮牌");
        await renderDisputesTab();
      } catch (e) { showToast(e.message, true); }
    },
    ackArgFact: async (argId, status) => {
      let note = "";
      if (status === "disputed") {
        note = prompt("请简述你对该事实陈述的异议原因（必填）：") || "";
        if (!note.trim()) { showToast("填写异议说明后方可提交", true); return; }
      }
      try {
        await api(`/api/disputes/${state.activeDisputeId}/arguments/${argId}/ack`, {
          method: "POST",
          body: JSON.stringify({ status, note: note.trim() }),
        });
        showToast(status === "agreed" ? "已认可该事实陈述" : "已记录事实异议");
        await loadDisputeDetail(state.activeDisputeId);
      } catch (e) { showToast(e.message, true); }
    },
    signDisputeClose: async () => {
      const contract_title = ($("close-contract-title")?.value || "").trim();
      const if_trigger = ($("close-if-trigger")?.value || "").trim();
      const then_rule = ($("close-then-rule")?.value || "").trim();
      if (!if_trigger || !then_rule) { showToast("请填写完整的「如果(触发) → 那么(执行)」契约条款", true); return; }
      try {
        const r = await api(`/api/disputes/${state.activeDisputeId}/close`, {
          method: "POST",
          body: JSON.stringify({ contract_title, if_trigger, then_rule }),
        });
        showToast(r.is_sealed ? "双方已签字结案，争议已翻篇封存并写入家庭契约！" : "己方已签字，等待另一方签字后即可翻篇封存");
        await renderDisputesTab();
      } catch (e) { showToast(e.message, true); }
    },
    previewRefChip: (argId, refIdx) => {
      const arg = (state.activeDisputeDetail?.arguments || []).find((a) => a.id === argId);
      const refItem = arg?.refs?.[refIdx];
      if (!refItem) return;
      openModal("站内证据引用快照", `<div class="notice"><strong>${esc(refItem.label)}</strong></div><div style="font-size:13px;margin-top:8px;white-space:pre-wrap;">${esc(refItem.snapshot || "无附加快照")}</div>`, async () => {});
    },
    archiveContract: async (cid) => {
      if (!confirm("确认归档/废止此家庭契约？")) return;
      try {
        await api(`/api/contracts/${cid}/archive`, { method: "PUT" });
        showToast("家庭契约已归档");
        await renderDisputesTab();
      } catch (e) { showToast(e.message, true); }
    },
    selectRulingRound: (idx) => { state.activeRulingIdx = idx; loadDisputeDetail(state.activeDisputeId); },
    runAdjudicate: async () => {
      try {
        const sel = $("ai-profile-select")?.value || "auto";
        const bodyPayload = sel.startsWith("profile:")
          ? { engine: "llm", llm_profile_id: Number(sel.slice(8)) }
          : { engine: sel };
        showToast("正在进行五步边界核验与裁决...");
        await api(`/api/disputes/${state.activeDisputeId}/adjudicate`, { method: "POST", body: JSON.stringify(bodyPayload) });
        state.activeRulingIdx = 0;
        showToast("裁决书已生成");
        await renderDisputesTab();
      } catch (e) { showToast(e.message, true); }
    },
    openCreateMemberModal: () => {
      let picker = null;
      openModal("为伴侣/家庭成员开设独立账号",
        `<div class="field-row"><label>账号名</label><input id="m-mem-user" required minlength="2" placeholder="如：wife" /></div>
         <div class="field-row"><label>称呼/昵称</label><input id="m-mem-disp" required placeholder="如：太太" /></div>
         <div class="field-row"><label>性别</label><select id="m-mem-gender"><option value="female">女 (♀)</option><option value="male">男 (♂)</option><option value="other">其他</option><option value="unspecified">暂不公开</option></select></div>
         <div class="field-row"><label>专属头像</label><div id="m-mem-avatar" class="avatar-picker-wrap"></div></div>
         <div class="field-row"><label>争议方归属</label><select id="m-mem-side"><option value="side_b">乙方</option><option value="side_a">甲方</option><option value="member">通用成员</option></select></div>
         <div class="field-row"><label>初始密码</label><input id="m-mem-pw" type="password" required minlength="6" /></div>`,
        async () => {
          await api("/api/family/members", {
            method: "POST",
            body: JSON.stringify({
              username: $("m-mem-user").value.trim(),
              display_name: $("m-mem-disp").value.trim(),
              gender: $("m-mem-gender").value,
              avatar: picker ? picker.getValue() : null,
              party_side: $("m-mem-side").value,
              password: $("m-mem-pw").value,
            }),
          });
          showToast("成员独立账号已创建");
          await renderSettings();
        });
      picker = mountAvatarPicker($("m-mem-avatar"), "preset:f_elegant", "female", $("m-mem-gender"));
    },
    openProfileModal: () => {
      let picker = null;
      openModal("编辑个人资料、性别与头像",
        `<div class="field-row"><label>称呼/昵称</label><input id="m-prof-disp" required value="${esc(state.user.display_name)}" /></div>
         <div class="field-row"><label>性别</label><select id="m-prof-gender"><option value="male" ${state.user.gender === "male" ? "selected" : ""}>男 (♂)</option><option value="female" ${state.user.gender === "female" ? "selected" : ""}>女 (♀)</option><option value="other" ${state.user.gender === "other" ? "selected" : ""}>其他</option><option value="unspecified" ${state.user.gender === "unspecified" ? "selected" : ""}>暂不公开</option></select></div>
         <div class="field-row"><label>专属头像</label><div id="m-prof-avatar" class="avatar-picker-wrap"></div></div>`,
        async () => {
          const r = await api("/api/auth/profile", {
            method: "PUT",
            body: JSON.stringify({
              display_name: $("m-prof-disp").value.trim(),
              gender: $("m-prof-gender").value,
              avatar: picker ? picker.getValue() : state.user.avatar,
            }),
          });
          showAuthGate(true, true, { ...r.user, family_name: $("sidebar-family-name").textContent, version: state.version });
          const fam = await api("/api/family/members").catch(() => ({ members: [] }));
          state.familyMembers = fam.members || [];
          showToast("个人资料与头像已更新");
          await switchTab(state.tab);
        });
      picker = mountAvatarPicker($("m-prof-avatar"), state.user.avatar, state.user.gender, $("m-prof-gender"));
    },
    openEditMemberModal: (memberId) => {
      const m = (state.familyMembers || []).find((x) => x.id === Number(memberId));
      if (!m) return;
      let picker = null;
      openModal(`编辑家庭成员资料：${m.display_name}`,
        `<div class="field-row"><label>称呼/昵称</label><input id="m-ed-disp" required value="${esc(m.display_name)}" /></div>
         <div class="field-row"><label>性别</label><select id="m-ed-gender"><option value="male" ${m.gender === "male" ? "selected" : ""}>男 (♂)</option><option value="female" ${m.gender === "female" ? "selected" : ""}>女 (♀)</option><option value="other" ${m.gender === "other" ? "selected" : ""}>其他</option><option value="unspecified" ${m.gender === "unspecified" ? "selected" : ""}>暂不公开</option></select></div>
         <div class="field-row"><label>争议方归属</label><select id="m-ed-side"><option value="side_a" ${m.party_side === "side_a" ? "selected" : ""}>甲方</option><option value="side_b" ${m.party_side === "side_b" ? "selected" : ""}>乙方</option><option value="member" ${m.party_side === "member" ? "selected" : ""}>通用成员</option></select></div>
         <div class="field-row"><label>专属头像</label><div id="m-ed-avatar" class="avatar-picker-wrap"></div></div>`,
        async () => {
          const r = await api(`/api/family/members/${m.id}`, {
            method: "PUT",
            body: JSON.stringify({
              display_name: $("m-ed-disp").value.trim(),
              gender: $("m-ed-gender").value,
              party_side: $("m-ed-side").value,
              avatar: picker ? picker.getValue() : m.avatar,
            }),
          });
          if (m.username === state.user.username) {
            showAuthGate(true, true, { ...r.user, family_name: $("sidebar-family-name").textContent, version: state.version });
          }
          showToast("成员性别与头像已保存");
          await renderSettings();
        });
      picker = mountAvatarPicker($("m-ed-avatar"), m.avatar, m.gender, $("m-ed-gender"));
    },
    rotateInviteCode: async () => {
      try {
        const r = await api("/api/family/invite-code/rotate", { method: "POST" });
        showToast(`新家庭邀请码：${r.invite_code}`);
        await renderSettings();
      } catch (e) { showToast(e.message, true); }
    },
  };

  function bindEvents() {
    $("auth-theme-btn").onclick = cycleTheme;
    $("theme-toggle-btn").onclick = cycleTheme;
    if ($("user-profile-pill")) $("user-profile-pill").onclick = () => window.__homeos.openProfileModal();
    setupAvatarPicker = mountAvatarPicker($("setup-avatar-picker"), "preset:m_gentleman", "male", $("setup-gender"));
    joinAvatarPicker = mountAvatarPicker($("join-avatar-picker"), "preset:f_elegant", "female", $("join-gender"));

    document.querySelectorAll("#auth-mode-tabs .subtab").forEach((btn) => {
      btn.onclick = () => {
        const mode = btn.dataset.authMode;
        document.querySelectorAll("#auth-mode-tabs .subtab").forEach((b) => b.classList.toggle("active", b === btn));
        $("login-form").classList.toggle("hidden", mode !== "login");
        $("join-form").classList.toggle("hidden", mode !== "join");
      };
    });

    $("setup-form").onsubmit = async (ev) => {
      ev.preventDefault();
      $("setup-error").classList.add("hidden");
      const pw = $("setup-password").value;
      if (pw !== $("setup-confirm").value) {
        $("setup-error").textContent = "两次输入的密码不一致";
        $("setup-error").classList.remove("hidden");
        return;
      }
      try {
        const res = await api("/api/auth/setup", {
          method: "POST",
          body: JSON.stringify({
            family_name: $("setup-family-name").value.trim(),
            username: $("setup-username").value.trim(),
            display_name: $("setup-display-name").value.trim(),
            gender: $("setup-gender").value,
            avatar: setupAvatarPicker ? setupAvatarPicker.getValue() : null,
            password: pw,
          }),
        });
        showAuthGate(true, true, res);
        const fam = await api("/api/family/members").catch(() => ({ members: [] }));
        state.familyMembers = fam.members || [];
        showToast(`家庭创建成功！邀请码：${res.invite_code}`);
        await switchTab("overview");
      } catch (e) {
        $("setup-error").textContent = e.message;
        $("setup-error").classList.remove("hidden");
      }
    };

    $("login-form").onsubmit = async (ev) => {
      ev.preventDefault();
      $("login-error").classList.add("hidden");
      try {
        const res = await api("/api/auth/login", {
          method: "POST",
          body: JSON.stringify({ username: $("login-username").value.trim(), password: $("login-password").value }),
        });
        $("login-password").value = "";
        showAuthGate(true, true, res);
        const fam = await api("/api/family/members").catch(() => ({ members: [] }));
        state.familyMembers = fam.members || [];
        await switchTab("overview");
      } catch (e) {
        $("login-error").textContent = e.message;
        $("login-error").classList.remove("hidden");
      }
    };

    $("join-form").onsubmit = async (ev) => {
      ev.preventDefault();
      $("join-error").classList.add("hidden");
      try {
        const res = await api("/api/auth/join", {
          method: "POST",
          body: JSON.stringify({
            invite_code: $("join-code").value.trim(),
            username: $("join-username").value.trim(),
            display_name: $("join-display").value.trim(),
            gender: $("join-gender").value,
            avatar: joinAvatarPicker ? joinAvatarPicker.getValue() : null,
            party_side: $("join-side").value,
            password: $("join-password").value,
          }),
        });
        $("join-password").value = "";
        showAuthGate(true, true, res);
        const fam = await api("/api/family/members").catch(() => ({ members: [] }));
        state.familyMembers = fam.members || [];
        showToast("已用独立账号加入家庭");
        await switchTab("overview");
      } catch (e) {
        $("join-error").textContent = e.message;
        $("join-error").classList.remove("hidden");
      }
    };

    $("logout-btn").onclick = async () => {
      await api("/api/auth/logout", { method: "POST" }).catch(() => {});
      showAuthGate(true, false, { version: state.version });
    };

    document.querySelectorAll("#main-nav .nav-item").forEach((b) => (b.onclick = () => switchTab(b.dataset.tab).catch((e) => showToast(e.message, true))));
    document.querySelectorAll("[data-goto]").forEach((b) => (b.onclick = () => switchTab(b.dataset.goto).catch((e) => showToast(e.message, true))));
    ["finance", "invest", "disputes", "decisions"].forEach((g) => {
      $(`${g}-subtabs`).querySelectorAll(".subtab").forEach((b) => (b.onclick = () => switchSubtab(g, b.dataset.subtab)));
    });

    $("tx-filter-btn").onclick = () => loadTransactions().catch((e) => showToast(e.message, true));
    $("budget-refresh-btn").onclick = () => loadBudgets().catch((e) => showToast(e.message, true));
    $("new-account-btn").onclick = () => openAccountModal(null);
    $("new-tx-btn").onclick = openTxModal;
    $("new-budget-btn").onclick = openBudgetModal;
    $("new-holding-btn").onclick = () => openHoldingModal(null);
    $("new-trade-btn").onclick = openTradeModal;
    $("new-trade-btn-2").onclick = openTradeModal;
    $("new-dispute-btn").onclick = () => openDisputeModal(null);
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
    $("new-decision-btn").onclick = () => openDecisionModal(null);
    $("new-resource-btn").onclick = () => openResourceModal(null);
    $("modal-close-btn").onclick = () => $("modal-dialog").close();
    $("modal-cancel-btn").onclick = () => $("modal-dialog").close();

    $("targets-form").onsubmit = async (ev) => {
      ev.preventDefault();
      $("targets-error").classList.add("hidden");
      const targets = Array.from(document.querySelectorAll("#targets-editor [data-target-class]")).map((r) => ({
        asset_class: r.dataset.targetClass,
        target_pct: Number(r.querySelector(".target-pct-input").value || 0),
        tolerance_pct: Number(r.querySelector(".target-tol-input").value || 5),
        note: "",
      }));
      try {
        await api("/api/invest/targets", { method: "PUT", body: JSON.stringify({ targets }) });
        showToast("目标配置已保存");
        await renderInvest();
      } catch (e) {
        $("targets-error").textContent = e.message;
        $("targets-error").classList.remove("hidden");
      }
    };

    $("settings-form").onsubmit = async (ev) => {
      ev.preventDefault();
      try {
        await api("/api/settings", {
          method: "PUT",
          body: JSON.stringify({
            family_name: $("set-family-name").value.trim(),
            fx_usd_cny: Number($("set-usd-cny").value),
            fx_hkd_cny: Number($("set-hkd-cny").value),
          }),
        });
        $("sidebar-family-name").textContent = $("set-family-name").value.trim();
        showToast("基础设置已保存");
      } catch (e) { showToast(e.message, true); }
    };

    $("new-llm-profile-btn").onclick = () => openLlmProfileModal(null);

    $("password-form").onsubmit = async (ev) => {
      ev.preventDefault();
      try {
        await api("/api/auth/change-password", {
          method: "POST",
          body: JSON.stringify({ old_password: $("pw-old").value, new_password: $("pw-new").value }),
        });
        $("pw-old").value = ""; $("pw-new").value = "";
        showToast("密码已更新");
      } catch (e) { showToast(e.message, true); }
    };

    $("export-btn").onclick = async () => {
      try {
        const bundle = await api("/api/export");
        const a = document.createElement("a");
        a.href = URL.createObjectURL(new Blob([JSON.stringify(bundle, null, 2)], { type: "application/json" }));
        a.download = `homeos-backup-${todayStr()}.json`;
        a.click();
        showToast("备份文件已导出");
      } catch (e) { showToast(e.message, true); }
    };

    $("import-file").onchange = async (ev) => {
      const f = ev.target.files?.[0];
      if (!f) return;
      try {
        const bundle = JSON.parse(await f.text());
        if (!confirm("导入备份将替换当前家庭数据，确认继续？")) return;
        await api("/api/import", { method: "POST", body: JSON.stringify(bundle) });
        showToast("备份已恢复");
        await switchTab("overview");
      } catch (e) { showToast(`导入失败: ${e.message}`, true); }
      finally { ev.target.value = ""; }
    };

    $("demo-btn").onclick = async () => {
      try { await api("/api/demo/load", { method: "POST" }); showToast("演示数据已加载"); await switchTab("overview"); }
      catch (e) { showToast(e.message, true); }
    };

    $("diag-refresh-btn").onclick = () => renderDiagnostics().catch((e) => showToast(e.message, true));
  }

  document.addEventListener("DOMContentLoaded", () => {
    bindEvents();
    bootstrap();
  });
})();
