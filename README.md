# Reader Next

Reader Next 是一个面向自用与二次开发的阅读 3.0 服务端：Rust 后端负责书源解析、账号、缓存和 AI 调用，Vue 前端负责书架、阅读器、本地书籍和阅读辅助。

> [!IMPORTANT]
> 本仓库是基于 [Maple0517/reader-next](https://github.com/Maple0517/reader-next) 继续维护的个人增强 fork，不是从零重写，也不代表上游项目。
>
> 项目的主体架构、基础功能和大量实现来自上游及更早的开源贡献者。本仓库只是在这些成果之上，根据维护者自己的使用需求补充功能、修复问题并发布可用镜像。

部分增强功能由维护者提出明确需求，并借助 AI 编程工具协助分析、实现和测试。AI 工具不是项目成果的原始来源；所有上游代码与历史贡献仍归其原作者和贡献者。本仓库发布前的功能取舍、测试和维护由当前维护者负责。

## 项目关系与致谢

本项目的演进关系如下：

1. [hectorqin/reader](https://github.com/hectorqin/reader) 提供了重要的阅读服务能力与项目基础。
2. [givenge/reader-rust](https://github.com/givenge/reader-rust) 进行了 Rust 服务端方向的探索与实现。
3. [Maple0517/reader-next](https://github.com/Maple0517/reader-next) 在此基础上持续维护，并发展了当前 Reader Next 的主体架构和大量功能。
4. 本仓库 [HoshimiyaYoku/reader-next](https://github.com/HoshimiyaYoku/reader-next) 基于上述成果，继续加入个人需要的增强和兼容性修复。

感谢所有原作者、维护者、贡献者、问题反馈者和书源作者。没有这些上游工作，就没有本仓库。

本仓库无意改变任何上游成果的归属。复制、修改或分发代码时，请同时尊重来源项目的许可证、版权声明和贡献历史；从上游同步代码时也应保留原有署名。

## 仓库定位

这个 fork 主要服务于维护者自己的实际阅读需求，同时公开发布，方便有相同需求的人使用和反馈。

- 保持 Reader Next 的核心使用方式，不把项目包装成全新的原创产品。
- 优先修复真实使用中遇到的书源、移动端、本地书籍和部署问题。
- 对上游 API、数据结构和发布节奏不作兼容承诺。
- 新功能以当前 fork 的实际使用需求和稳定性为先。
- 本项目为个人维护分支，并非上述上游仓库的官方版本。

## 使用、版权与下架说明

本项目是通用的阅读管理与书源解析工具，仅提供软件能力。当前仓库及其官方发布镜像不内置、不汇编、不推荐，也不主动分发第三方书源规则、书源订阅地址或未经授权的作品内容。

用户自行导入的书源、访问地址、账号信息，以及由自建实例产生的搜索结果、缓存和下载内容，均由相应用户或实例部署者自行管理。使用者应确认自己有权访问和使用相关内容，并遵守所在地法律法规、内容提供方的使用条款及知识产权要求。请勿使用本项目绕过付费、数字版权保护、访问控制或其他技术保护措施，也不要将获取的内容用于未经授权的传播或商业用途。

本项目维护者不对第三方书源的合法性、准确性、可用性或安全性作任何保证，也不对用户自行配置、部署或使用所产生的行为与后果承担承诺。本段说明不能替代适用法律，也不构成法律意见；如对具体使用场景存在疑问，请停止使用相关书源或内容，并咨询具备相应司法辖区资质的专业人士。

如果权利人认为本仓库中的代码、文档、链接或其他材料侵犯其合法权益，可以通过当前仓库的 Issue 提交权利通知，并尽量提供具体位置、权利依据、联系方式和期望处理方式。请勿在公开 Issue 中提交身份证件、账号凭据或其他敏感信息。收到合理且信息充分的通知后，维护者会及时核查，并可视情况删除相关材料、链接或功能说明；必要时可先行下架，且无需等待下一版本发布。

## 当前能力

以下能力主要继承自 Reader Next 及其上游，并在本仓库中继续维护：

- 自定义书源：搜索、详情、目录和正文解析。
- 多规则解析：CSS Selector、JSONPath、XPath、Regex 和 JavaScript。
- 服务端书架：书架、分组、最近阅读、阅读进度和章节缓存。
- 本地书籍：TXT、EPUB、MOBI、PDF 上传、章节解析和跨设备阅读。
- Kindle 轻量阅读入口：在实验性浏览器使用现有账号、书架和章节进度。
- 阅读主题：支持跟随系统、白天和黑夜模式，可分别保存日间与夜间的背景色、文字色。
- AI 章节摘要：阅读页摘要、要点列表、自动生成和详细程度控制。
- AI 资料与追赶：整理剧情、世界观、角色、关系和地图资料，后台处理已读章节。
- AI provider preset：兼容常见 OpenAI、Responses、Claude 和 Gemini 风格入口。
- WebDAV 备份与恢复。
- RSS、TTS、缓存管理、用户和权限管理。

## 本 fork 的近期增强

相对于 fork 时的上游版本，本仓库近期主要增加或改进了：

当前稳定版本为 [v1.1.1](https://github.com/HoshimiyaYoku/reader-next/releases/tag/v1.1.1)。

- 改善 iOS 添加到主屏幕后启动时的安全区域与底部空白问题。
- 增加“搜索更多”能力，允许继续扩大搜索范围和深度。
- 加强聚合书源兼容性，保存书籍与章节变量，兼容 `java.get/put` 和 `book/chapter.putVariable`。
- 修复聚合书源试读正常、加入书架后因上下文丢失而无法阅读的问题。
- 本地书籍支持重命名、搜索封面和上传自定义封面。
- 书源书籍加入书架后支持上传自定义封面，或从其他书源搜索并选用封面。
- 手机阅读控制栏显示当前章节名称、章节序号和总章节数。
- 正文页常驻显示章节序号与章节名、书名、全书阅读进度和当前时间。
- 阅读器支持跟随系统切换明暗模式，并分别配置白天、黑夜的背景色和文字色；字体与排版设置保持共用。
- 听书支持 OpenAI 兼容的 HTTP/HTTPS 基础地址、`/v1` 地址或完整 `/audio/speech` 地址；本机及局域网地址保持浏览器直连，公共 HTTPS 地址通过后端安全代理规避跨域限制。
- 新增微软 Azure Speech REST 听书引擎，可配置区域、Speech Key、音色、音频格式、语速和语调；语音密钥不会写入 WebDAV 备份。
- Edge 浏览器公开给 Web Speech 的微软在线音色可直接通过“系统语音”使用；本项目不调用未公开的 Edge“大声朗读”私有接口。
- 听书会从当前阅读页顶部段落开始，并在左右翻页模式下随朗读进度自动切页；合并语音请求不会跨页跳读。
- 选中文字后的悬浮菜单支持“从本段听”、加入书签，以及快速添加本书或书源净化规则；跨段选择从选区第一段开始。
- 从书架或最近阅读打开书籍时，仅恢复所选书籍的在线章节和位置。切换书籍后，之前的恢复或章节请求不会覆盖当前选择。
- 阅读进度保存使用 revision 冲突保护，迟到的旧设备请求不会覆盖服务器上的更新进度。
- 自定义主题背景主要用于书架主界面，支持多端同步、离线缓存、屏幕适配和遮罩调节；正文背景默认关闭，可按需单独启用，本地缓存按账号隔离。
- 听书增加音量、自定义 1–1440 分钟定时停止与远程语音双缓冲，跨页时保持完整段落连续播放。
- 浏览器章节缓存默认限制为 200 MiB/30 天；服务端章节缓存默认限制为 1 GiB/30 天，并按最近使用时间自动清理。
- 手机目录提供明确的刷新入口，并使用书籍真实 `tocUrl` 刷新。

完整变化以 [Releases](https://github.com/HoshimiyaYoku/reader-next/releases) 和 Git 提交记录为准。

## 使用入口

- 当前仓库：https://github.com/HoshimiyaYoku/reader-next
- 版本发布：https://github.com/HoshimiyaYoku/reader-next/releases
- Docker 镜像：`ghcr.io/hoshimiyayoku/reader-next`
- 上游文档站：https://maple0517.github.io/reader-next/

上游文档可以帮助理解 Reader Next 的基本使用方式，但本 fork 的新增功能和实际行为请以当前仓库为准。

## Kindle 轻量阅读

在 Kindle 实验性浏览器打开部署地址下的 `/kindle`，用平时在手机或电脑上使用的 Reader Next 账号登录。书架、继续阅读、目录和翻页都支持关闭 JavaScript，正文为黑字白底的单栏纯文本。目标设备为 Kindle Paperwhite 2（固件 5.12.2），已用禁用 JavaScript 的桌面浏览器验证，真机显示和 HTTPS 尚待确认。

- 登录时勾选「记住登录」，浏览器可保存登录状态最多 30 天。连续 7 天未使用时，服务端会话会过期。
- 点正文上方的「字号 · 翻页布局」，可选 18、22、26、30、34 px。浏览器会记住选择。
- 底部翻页栏默认左右分开。可选「左手模式」或「右手模式」，把两个按钮移到同一边。页长由服务端估算，实际显示可继续滚动。
- 「上一章／下一章」和目录选章会同步章节进度。章内翻页与调整字号只影响当前浏览器。若其他设备已保存新进度，可点「继续最新进度」。

## Docker 部署

镜像包含 Rust 后端和已构建的 Vue 前端，容器内默认监听 `18080`，数据写入 `/app/storage`。

```bash
docker run -d \
  --name reader-next \
  --restart unless-stopped \
  -p 18080:18080 \
  -v reader-storage:/app/storage \
  ghcr.io/hoshimiyayoku/reader-next:latest
```

打开：

```text
http://localhost:18080
```

推荐用 Compose 管理：

```bash
cp deploy/env.docker.example .env.docker
docker compose -f deploy/compose.yml up -d
```

如果需要把仓库里的 `storage/reader.db` 挂给 Docker，同时把本地开发隔离到另一份数据库，可以使用：

```bash
docker compose -f deploy/compose.local.yml up -d
```

该配置默认把 `./storage` 挂载到容器的 `/app/storage`，并监听 `28080`。本地开发可以使用独立数据库：

```bash
cp .env.dev.example .env.dev
./scripts/run-dev.sh
```

升级镜像：

```bash
docker compose -f deploy/compose.yml pull
docker compose -f deploy/compose.yml up -d
```

> [!WARNING]
> SQLite 数据库、上传文件和缓存都在 `/app/storage`。必须挂载 volume 或宿主机目录，否则删除容器会丢失数据。

常用镜像标签：

- `ghcr.io/hoshimiyayoku/reader-next:latest`：最新稳定版本。
- `ghcr.io/hoshimiyayoku/reader-next:vX.Y.Z`：固定版本。
- `ghcr.io/hoshimiyayoku/reader-next:X.Y.Z`：同一固定版本，不带 `v`。
- `ghcr.io/hoshimiyayoku/reader-next:X.Y`：同一 minor 系列的最新版本。

完整 Docker 部署说明见 [docs/deploy/docker.md](docs/deploy/docker.md)。

## 本地开发

默认使用单端口模式：先构建前端，再由 Rust 服务端同时提供页面和 `/reader3/*` API。

```bash
cd frontend
npm install
npm run build

cd ..
SERVER_PORT=18080 cargo run
```

打开：

```text
http://localhost:18080
```

只有需要前端热更新时才单独运行 Vite：

```bash
cd frontend
npm run dev
```

Vite 默认监听 `5173`，并把 `/reader3` 代理到后端端口。

## 常用命令

```bash
# 后端
cargo run
cargo test
cargo build --release

# 前端
cd frontend
npm run build
npm run test

# 文档站
cd docs
npm run docs:dev
npm run docs:build
```

## 配置

配置从 `.env` 或环境变量读取，嵌套配置使用 `__` 分隔。完整示例见 [.env.example](.env.example)。

| 配置 | 默认值 | 说明 |
| --- | --- | --- |
| `SERVER_HOST` | `0.0.0.0` | 服务监听地址 |
| `SERVER_PORT` | `18080` | 服务端口 |
| `DATABASE_URL` | `sqlite:storage/reader.db?mode=rwc` | SQLite 数据库 |
| `WEB_ROOT` | `frontend/dist` | 前端静态资源目录 |
| `SECURE` | `false` | 是否启用安全模式 |
| `SECURE_KEY` | 空 | 安全模式密钥，生产环境不要写进镜像 |
| `INVITE_CODE` | 空 | 注册邀请码 |
| `USER_LIMIT` | `50` | 最大用户数 |
| `USER_BOOK_LIMIT` | `2000` | 每用户最大书籍数 |
| `LOG_LEVEL` | `info` | 日志级别 |
| `REQUEST_TIMEOUT_SECS` | `15` | HTTP 请求超时（秒） |
| `CACHE_MAX_BYTES` | `1073741824` | 服务端章节缓存总上限（字节） |
| `CACHE_MAX_AGE_DAYS` | `30` | 服务端章节缓存最长保留天数 |

`storage/` 是本地运行数据，不应提交到 Git。
`target/` 是 Rust 本地编译产物，不是运行数据；反复切换构建目标或配置后可能明显膨胀，可用 `cargo clean` 安全重建。

## 项目结构

```text
src/api/       HTTP handlers 和 /reader3 路由
src/app/       应用启动、配置加载
src/crawler/   HTTP 客户端
src/model/     数据模型和 DTO
src/parser/    CSS / JSONPath / XPath / JS / Regex 规则解析
src/service/   书源、书架、AI、章节摘要、本地书籍等业务逻辑
src/storage/   SQLite、文件缓存和上传资源
src/util/      通用工具函数
frontend/      Vue 3 + Vite + Pinia 前端
docs/          VitePress 文档站
```

阅读器前端按职责拆分维护：`ReaderView.vue` 负责页面编排，阅读器样式位于 `frontend/src/styles/reader-view.css`，纯展示逻辑位于 `frontend/src/views/reader/`；reader store 的配置迁移与主题模型、背景同步控制器位于 `frontend/src/stores/reader/`。

## 问题反馈

提交 Issue 时，建议说明：

- 使用的版本号和部署方式。
- 手机或浏览器型号。
- 可以复现问题的操作步骤。
- 相关日志或截图。
- 涉及书源时，请先移除账号、Cookie、Token 等敏感信息。

书源失效也可能来自目标网站变化、登录限制或规则本身，并不一定是 Reader Next 的程序问题。
