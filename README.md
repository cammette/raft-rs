# Rust slog 日志级别判断与输出指南

## 概述

slog 是 Rust 生态系统中一个高性能的结构化日志库。它提供了灵活的日志级别控制机制，允许开发者根据不同的环境需求配置日志输出。

## 日志级别

slog 定义了以下日志级别（从低到高）：

1. **TRACE** - 最详细的调试信息
2. **DEBUG** - 调试信息
3. **INFO** - 一般信息
4. **WARN** - 警告信息
5. **ERROR** - 错误信息
6. **CRITICAL** - 严重错误信息

## 核心概念

### 1. Drain（输出器）
Drain 是 slog 的核心概念，负责实际输出日志。常见的 Drain 类型：
- `TermDecorator` - 终端输出，支持颜色
- `FullFormat` - 完整格式输出
- `LevelFilter` - 日志级别过滤器
- `Async` - 异步输出，提高性能

### 2. Logger（日志记录器）
Logger 是应用程序使用的接口，它包含：
- 一个 Drain 用于输出
- 结构化数据（键值对）
- 子 Logger 支持

## 日志级别判断机制

### 1. 级别过滤
```rust
use slog::{Level, LevelFilter};

// 只输出 INFO 及以上级别的日志
let drain = LevelFilter::new(drain, Level::Info).fuse();
```

### 2. 条件日志输出
```rust
// 使用 log_enabled! 宏检查日志级别
if log_enabled!(Level::Debug) {
    let expensive_result = expensive_operation();
    debug!(logger, "结果"; "data" => expensive_result);
}

// 使用 is_enabled 方法
if logger.is_enabled(Level::Debug) {
    debug!(logger, "调试信息");
}
```

### 3. 自定义级别判断
```rust
fn should_log(level: Level, current_level: Level) -> bool {
    level.as_usize() >= current_level.as_usize()
}
```

## 实际使用示例

### 基本配置
```rust
use slog::{Drain, Logger, Level, o};
use slog_term::{FullFormat, TermDecorator};
use slog_async::Async;

// 创建日志输出器
let decorator = TermDecorator::new().build();
let drain = FullFormat::new(decorator).build().fuse();

// 设置日志级别
let drain = LevelFilter::new(drain, Level::Info).fuse();

// 异步输出
let drain = Async::new(drain)
    .chan_size(4096)
    .build()
    .fuse();

// 创建 Logger
let logger = Logger::root(drain, o!("version" => "1.0.0"));
```

### 不同级别的日志输出
```rust
// TRACE - 最详细的信息
trace!(logger, "详细的调试信息"; "detail" => "调用栈信息");

// DEBUG - 调试信息
debug!(logger, "调试信息"; "debug_info" => "变量值");

// INFO - 一般信息
info!(logger, "用户登录"; "user_id" => 123, "action" => "login");

// WARN - 警告信息
warn!(logger, "磁盘空间不足"; "available" => "1GB");

// ERROR - 错误信息
error!(logger, "数据库连接失败"; "error_code" => 500);
```

### 结构化日志
```rust
// 使用 o! 宏创建结构化数据
let request_data = o!(
    "method" => "POST",
    "path" => "/api/users",
    "client_ip" => "192.168.1.100",
    "request_id" => "req-12345"
);

info!(logger, "收到 HTTP 请求"; request_data);
```

### 动态配置日志级别
```rust
// 从环境变量读取日志级别
let log_level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());
let level = match log_level.to_lowercase().as_str() {
    "trace" => Level::Trace,
    "debug" => Level::Debug,
    "info" => Level::Info,
    "warn" => Level::Warning,
    "error" => Level::Error,
    "critical" => Level::Critical,
    _ => Level::Info,
};

// 创建对应级别的 Logger
let drain = LevelFilter::new(drain, level).fuse();
```

## 性能优化

### 1. 避免昂贵的计算
```rust
// 不好的做法：总是执行昂贵操作
let result = expensive_operation();
debug!(logger, "结果"; "data" => result);

// 好的做法：先检查日志级别
if log_enabled!(Level::Debug) {
    let result = expensive_operation();
    debug!(logger, "结果"; "data" => result);
}
```

### 2. 使用异步输出
```rust
let drain = Async::new(drain)
    .chan_size(4096)
    .overflow_strategy(slog_async::OverflowStrategy::Block)
    .build()
    .fuse();
```

## 最佳实践

1. **合理设置日志级别**：生产环境通常使用 INFO 或 WARN，开发环境可以使用 DEBUG 或 TRACE

2. **使用结构化日志**：通过键值对记录上下文信息，便于日志分析

3. **避免日志中的副作用**：日志输出不应该影响程序的主要逻辑

4. **性能考虑**：对于昂贵的操作，使用 `log_enabled!` 宏检查日志级别

5. **错误处理**：在错误处理中记录足够的上下文信息

## 运行示例

```bash
# 编译并运行
cargo run

# 设置环境变量控制日志级别
LOG_LEVEL=debug cargo run
LOG_LEVEL=trace cargo run
LOG_LEVEL=warn cargo run
```

## 总结

slog 提供了强大的日志级别控制机制，通过合理配置可以：
- 在开发时获得详细的调试信息
- 在生产环境中只输出必要的信息
- 通过结构化日志提高日志的可读性和可分析性
- 通过异步输出和级别过滤优化性能

这种灵活的配置使得 slog 成为 Rust 项目中日志记录的首选方案。
