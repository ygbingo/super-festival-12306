# 12306 Rust抢票脚本

## 项目介绍

这是一个使用Rust语言开发的12306网站抢票脚本，支持自动登录、余票查询、订票和支付功能。

## 功能特性

- 自动登录12306网站
- 实时查询余票信息
- 自动提交订票请求
- 支持多线程并发抢票
- 配置灵活，易于使用

## 技术栈

- Rust语言
- reqwest HTTP客户端库
- tokio 异步运行时
- serde 序列化/反序列化库

## 目录结构

```
super-festival-12306/
├── src/
│   ├── main.rs              # 主入口文件
│   ├── core/
│   │   ├── mod.rs           # 核心模块
│   │   └── engine.rs        # 抢票引擎
│   ├── network/
│   │   ├── mod.rs           # 网络模块
│   │   └── http_client.rs   # HTTP客户端
│   ├── login/
│   │   ├── mod.rs           # 登录模块
│   │   └── auth.rs          # 身份认证
│   ├── ticket/
│   │   ├── mod.rs           # 票务模块
│   │   ├── query.rs         # 余票查询
│   │   └── book.rs          # 订票功能
│   ├── config/
│   │   ├── mod.rs           # 配置模块
│   │   └── settings.rs      # 配置管理
│   └── utils/
│       ├── mod.rs           # 工具模块
│       └── logger.rs        # 日志工具
├── Cargo.toml               # Rust项目配置文件
├── config.toml              # 抢票配置文件
└── README.md                # 项目说明文件
```

## 快速开始

### 1. 安装依赖

```bash
cargo build
```

### 2. 配置抢票信息

编辑 `config.toml` 文件，填写以下信息：

```toml
[user]
username = "your_12306_username"
password = "your_12306_password"

[ticket]
from_station = "北京"
to_station = "上海"
date = "2026-02-10"
train_number = "G101"
seat_type = "二等座"

[settings]
poll_interval = 5000  # 轮询间隔（毫秒）
max_retries = 10      # 最大重试次数
```

### 3. 运行抢票脚本

```bash
cargo run
```

## 注意事项

1. 本脚本仅供学习和研究使用，请勿用于商业用途
2. 请遵守12306网站的使用规则，不要过度请求导致服务器负担
3. 由于12306网站可能会更新API，脚本可能需要定期维护

## 免责声明

本项目仅作为技术学习和研究目的，使用本脚本产生的一切后果由使用者自行承担。
