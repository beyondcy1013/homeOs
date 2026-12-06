---
name: homeos-ops
description: HomeOS 家庭决策、财务、投资、争议AI裁判与资源管理系统运维与发布入口：Rust/Axum 后端、SQLite 存储、Argon2id 同家庭多账号鉴权、AI 五步边界裁判、webClx 队列编译部署、Android 客户端发版与 GitHub Pages 同步。
---

# HomeOS 运维手册 (`homeos-ops`)

## 1. 架构与权威路径

- **当前版本**：`1.26.12`（Android `versionCode = 1026012`）
- **源码仓库**：`/home/codes/apps/homeOs`
- **Cargo Target**：`/data/cargo-target/homeOs`（通过 `./target` 软链接挂载）
- **运行目录**：`/home/bin/homeOs/`
  - 二进制：`/home/bin/homeOs/homeos`（单备份 `/home/bin/homeOs/homeos.bak`）
  - 数据库：`/home/bin/homeOs/data/homeos.db`（SQLite WAL 模式）
  - 静态前端：`/home/bin/homeOs/static` -> `/home/codes/apps/homeOs/static`
  - Android 更新仓库：`/home/bin/homeOs/updates/`（`homeOs-<version>.apk` 与 `android-manifest.json`）
- **systemd 服务**：`homeos.service`
- **权威监听端口**：`0.0.0.0:18610`
  - 局域网：`http://192.168.3.2:18610`
  - 公网：`http://fpsq.xyz:18610`
  - GitHub Pages 门户：`https://beyondcy1013.github.io/homeOs/`

## 2. 核心鉴权与业务模块

- **同家庭多账号**：首位管理员通过 `POST /api/auth/setup` 创建家庭与邀请码；伴侣或成员凭邀请码通过 `POST /api/auth/join` 注册独立账号加入同一家庭，共享账本但各自独立署名、不可互改争议陈述。
- **争议管理与 AI 五步边界裁判**：`/api/disputes/*` 支持双方举证道理（`fact`/`bottom_line`/`evidence`/`cost_impact`/`principle`/`emotion_need`）、AI 五步边界裁决（`POST /api/disputes/:id/adjudicate`，强制非 50/50 反和稀泥）与事后进展反思记录（`/api/disputes/:id/reflections`）。
- **家庭项目、权责复核与不可篡改历史账本**：`/api/projects/*` 区分负责人与复核人（`owner_user_id` / `reviewer_user_id`），支持追加进展与本人修订（`revision_no`）；`/api/projects/:id/reviews*` 严格校验复核人身份、满意度、客观依据与立场（`approve`/`oppose`/`reserve` + 保留维度 `result_progress`/`plan_approach`/`both`）；所有关键变更记入 `immutable_history`（SQLite 防篡改触发器 + SHA-256 链校验，`/api/history` 只读）。
- **多大模型配置与切换**：`/api/llm/profiles*` 支持添加/切换/测试多套大模型（`openai_compatible`/`anthropic`/`gemini`），返回脱敏密钥提示且历史日志自动剥离 `api_key`，争议裁决时可通过 `llm_profile_id` 实时指定或切换不同模型。

## 3. 环境变量

- `HOMEOS_BIND`：默认 `0.0.0.0:18610`
- `HOMEOS_DATA_DIR`：SQLite 数据目录（默认 `/home/bin/homeOs/data`）
- `HOMEOS_STATIC_DIR`：前端静态资源目录
- `HOMEOS_UPDATES_DIR`：Android 更新目录
- `HOMEOS_COOKIE_SECURE`：`true` 时启用 `Secure` Cookie（HTTPS 反代场景）
- `HOMEOS_CORS_ORIGINS`：额外允许跨域的前端源（逗号分隔）
- `HOMEOS_INIT_ADMIN_USER` / `HOMEOS_INIT_ADMIN_PASSWORD`：仅在 `users` 表为空时自动初始化家庭与管理员

## 4. 编译、测试与部署（统一走 webClx 队列）

- **运行 Rust 测试**（通过 USTC 稀疏镜像直连，避开 systemd worker 代理 504）：
  ```bash
  bash /home/root/.codex/skills/webclx-compile-and-deploy/scripts/request-webclx-compile-api.sh \
    --project homeOs \
    --project-dir /home/codes/apps/homeOs \
    --command 'env -u HTTP_PROXY -u HTTPS_PROXY -u ALL_PROXY -u http_proxy -u https_proxy -u all_proxy cargo test --config '\''source.crates-io.replace-with="ustc"'\'' --config '\''source.ustc.registry="sparse+https://mirrors.ustc.edu.cn/crates.io-index/"'\''' \
    --note '运行 HomeOS Rust 测试。'
  ```
- **编译并部署生产服务**：
  ```bash
  bash /home/root/.codex/skills/webclx-compile-and-deploy/scripts/request-webclx-deploy-api.sh \
    --project homeOs \
    --project-dir /home/codes/apps/homeOs \
    --command 'env -u HTTP_PROXY -u HTTPS_PROXY -u ALL_PROXY -u http_proxy -u https_proxy -u all_proxy cargo build --release --locked --config '\''source.crates-io.replace-with="ustc"'\'' --config '\''source.ustc.registry="sparse+https://mirrors.ustc.edu.cn/crates.io-index/"'\''' \
    --install-cmd bash --install-arg scripts/deploy.sh \
    --required-artifact target/release/homeos \
    --audit-path /home/bin/homeOs \
    --note '编译并部署 HomeOS 生产服务。'
  ```
- **构建并发布 Android APK**：
  ```bash
  bash /home/root/.codex/skills/webclx-compile-and-deploy/scripts/request-webclx-android-release.sh \
    --project homeOs \
    --project-dir /home/codes/apps/homeOs/android \
    --command 'ANDROID_HOME=/home/codes/Android/Sdk ./gradlew :app:testDebugUnitTest assembleRelease' \
    --note '构建并发布 HomeOS Android APK。'
  ```
  发布成功后同步本机应用内更新仓库：
  ```bash
  bash /home/codes/apps/homeOs/scripts/sync-android-update-repo.sh
  ```

## 5. 健康探针与常见排障

- `GET /healthz` -> `{"ok":true,"service":"homeOs","version":"1.26.12"}`
- `GET /api/version` -> 返回 `version`、`commit`、`build_time`
- `GET /api/update/manifest/android` -> 返回 Android 更新清单与 SHA-256
- 业务接口均受 `AuthSession` 保护，未登录恒返回 `401`；跨账号篡改他人道理/反思返回 `403`。
- 查看运行日志：`journalctl -u homeos.service -n 100 --no-pager` 或登录后进入 WebUI「调试诊断」Tab。
