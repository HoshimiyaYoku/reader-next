---
layout: home

hero:
  name: "Reader Next"
  text: "带 AI 阅读辅助的阅读 3.0 服务端"
  tagline: 自定义书源、服务端书架、本地 TXT、章节摘要、AI 资料和模型 provider preset，集中在一个 Rust + Vue 应用里。
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/quickstart
    - theme: alt
      text: Kindle 阅读
      link: "#kindle"
    - theme: alt
      text: 章节摘要栏
      link: /guide/chapter-summary
    - theme: alt
      text: 近期变更
      link: /guide/recent-changes

features:
  - icon: 📖
    title: 阅读主链路
    details: 书源搜索、目录解析、章节缓存、服务端书架、跨设备进度和本地 TXT 都走同一套后端。
  - icon: 📄
    title: Kindle 轻量阅读
    details: 通过 /kindle 共用账号、书架和章节进度，支持五档字号和章内按钮翻页。
  - icon: ✦
    title: 章节摘要栏
    details: 阅读页侧边摘要支持自动生成、手动重生成、要点合并展示、隐藏状态持久化和详细程度控制。
  - icon: 🧠
    title: AI 资料
    details: 按已读章节整理剧情、世界观、角色、地点、关系和地图，适合长篇小说回顾。
  - icon: ⚙️
    title: Provider preset
    details: 文本模型接口路径可配置，兼容 OpenAI 风格网关、Responses、Claude/Gemini 兼容转发等常见部署。
---

## 当前定位

Reader Next 是一个独立维护的阅读服务端。它不追求做通用平台，优先把自用阅读体验做稳：书源阅读、本地 TXT、跨设备进度、AI 资料和章节摘要都围绕“长篇阅读不丢上下文”展开。

## Kindle 轻量阅读 {#kindle}

在 Kindle 实验性浏览器打开部署地址下的 `/kindle`。用现有 Reader Next 账号登录后，从书架继续阅读或进入目录。登录、目录和正文操作都可以在关闭 JavaScript 时使用。

点正文顶部的「字号 · 翻页布局」可选 18、22、26、30、34 px。选择保存在当前浏览器。底部翻页栏可设为左右分开、左手模式或右手模式。页长按字号估算，可继续滚动。选章或跨章时同步章节进度，遇到其他设备更新可点「继续最新进度」。

面向 Kindle Paperwhite 2（固件 5.12.2）。桌面浏览器已验证无 JavaScript 的阅读流程，真机显示及目标部署的 HTTPS 连接尚待确认。

## 最近主线

- 摘要栏从普通卡片改成阅读页侧边栏，支持隐藏后刷新不自动弹出。
- 要点样式收敛为同一块内容，不再每条一个高亮框。
- 摘要生成的详细程度变成真实 prompt 约束：短、正常、详细会影响摘要长度和要点数量。
- 设置面板删掉重复开关，生成栏只保留必要控制。
- AI Text provider preset 支持可配置文本接口路径，减少不同模型网关的接入摩擦。
- 本地 TXT、AI 资料和跨设备进度继续保留为主线能力。

继续阅读：[近期变更](/guide/recent-changes)。
