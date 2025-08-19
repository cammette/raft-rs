# Rust slog 日志级别判断与输出机制详解

## 1. 日志级别层次结构

slog 定义了 6 个日志级别，按严重程度递增：

```rust
pub enum Level {
    Critical = 1,
    Error = 2,
    Warning = 3,
    Info = 4,
    Debug = 5,
    Trace = 6,
}
```

**重要**：数字越小，级别越高。这意味着：
- `Level::Critical` (1) 是最高级别
- `Level::Trace` (6) 是最低级别

## 2. 日志级别判断机制

### 2.1 级别过滤原理

slog 使用 `LevelFilter` 来过滤日志：

```rust
use slog::{Level, LevelFilter};

// 设置只输出 INFO 及以上级别的日志
let drain = LevelFilter::new(drain, Level::Info).fuse();
```

**判断逻辑**：
```rust
// 伪代码展示判断逻辑
fn should_log(message_level: Level, filter_level: Level) -> bool {
    message_level.as_usize() <= filter_level.as_usize()
}
```

**示例**：
- 如果设置 `Level::Info`，则：
  - `Critical` (1) ✅ 输出
  - `Error` (2) ✅ 输出  
  - `Warning` (3) ✅ 输出
  - `Info` (4) ✅ 输出
  - `Debug` (5) ❌ 不输出
  - `Trace` (6) ❌ 不输出

### 2.2 实际判断过程

当调用日志宏时，slog 内部执行以下步骤：

1. **检查级别**：比较消息级别与过滤器级别
2. **格式化消息**：如果级别通过，则格式化日志消息
3. **输出到 Drain**：将格式化后的消息发送到 Drain 进行输出

```rust
// 内部实现逻辑（简化版）
macro_rules! info {
    ($logger:expr, $msg:expr; $($key:expr => $val:expr),*) => {
        if $logger.is_enabled(Level::Info) {
            // 格式化消息
            let record = Record::new(...);
            // 输出到 Drain
            $logger.log(record);
        }
    }
}
```

## 3. 日志级别配置方法

### 3.1 静态配置

```rust
use slog::{Level, LevelFilter};

// 方法1：直接设置级别
let drain = LevelFilter::new(drain, Level::Debug).fuse();

// 方法2：根据编译时条件设置
#[cfg(debug_assertions)]
let level = Level::Debug;
#[cfg(not(debug_assertions))]
let level = Level::Info;

let drain = LevelFilter::new(drain, level).fuse();
```

### 3.2 动态配置

```rust
// 从环境变量读取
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

let drain = LevelFilter::new(drain, level).fuse();
```

### 3.3 运行时配置

```rust
use std::sync::Mutex;

// 使用 Mutex 包装 Drain 以支持运行时修改
let drain = Mutex::new(LevelFilter::new(drain, Level::Info)).fuse();

// 在运行时修改日志级别
fn change_log_level(drain: &Mutex<LevelFilter<...>>, new_level: Level) {
    if let Ok(mut filter) = drain.lock() {
        // 修改过滤器级别
        // 注意：这需要自定义实现
    }
}
```

## 4. 性能优化策略

### 4.1 使用 log_enabled! 宏

```rust
// 避免昂贵的计算
if log_enabled!(Level::Debug) {
    let expensive_result = expensive_operation();
    debug!(logger, "结果"; "data" => expensive_result);
}
```

### 4.2 使用 is_enabled 方法

```rust
// 检查特定 Logger 的级别
if logger.is_enabled(Level::Debug) {
    debug!(logger, "调试信息");
}
```

### 4.3 条件编译

```rust
#[cfg(debug_assertions)]
{
    trace!(logger, "详细的调试信息");
}
```

## 5. 实际使用场景

### 5.1 开发环境配置

```rust
// 开发环境：输出所有日志
let level = if cfg!(debug_assertions) {
    Level::Trace
} else {
    Level::Info
};

let drain = LevelFilter::new(drain, level).fuse();
```

### 5.2 生产环境配置

```rust
// 生产环境：只输出重要信息
let level = match std::env::var("ENV").as_deref() {
    Ok("production") => Level::Warn,
    Ok("staging") => Level::Info,
    _ => Level::Debug,
};

let drain = LevelFilter::new(drain, level).fuse();
```

### 5.3 错误处理中的日志

```rust
fn handle_request(logger: &Logger) -> Result<Response, Error> {
    match process_request() {
        Ok(response) => {
            info!(logger, "请求处理成功"; "status" => 200);
            Ok(response)
        }
        Err(e) => {
            error!(logger, "请求处理失败"; "error" => ?e, "status" => 500);
            Err(e)
        }
    }
}
```

## 6. 日志级别选择指南

### 6.1 各级别的使用场景

- **TRACE**: 函数调用、变量值、详细的执行流程
- **DEBUG**: 调试信息、中间状态、性能指标
- **INFO**: 重要的业务事件、用户操作、系统状态
- **WARN**: 潜在问题、性能警告、资源不足
- **ERROR**: 错误、异常、失败的操作
- **CRITICAL**: 系统崩溃、数据丢失、安全事件

### 6.2 环境配置建议

```rust
// 开发环境
LOG_LEVEL=debug  // 或 trace

// 测试环境  
LOG_LEVEL=info

// 生产环境
LOG_LEVEL=warn   // 或 error

// 紧急情况
LOG_LEVEL=critical
```

## 7. 调试技巧

### 7.1 临时启用详细日志

```bash
# 临时设置环境变量
LOG_LEVEL=trace cargo run

# 或者在代码中临时修改
let drain = LevelFilter::new(drain, Level::Trace).fuse();
```

### 7.2 检查当前日志级别

```rust
// 检查 Logger 是否支持某个级别
if logger.is_enabled(Level::Debug) {
    println!("DEBUG 级别已启用");
} else {
    println!("DEBUG 级别未启用");
}
```

### 7.3 日志级别统计

```rust
// 可以创建自定义 Drain 来统计不同级别的日志数量
struct LogCounter {
    trace_count: AtomicUsize,
    debug_count: AtomicUsize,
    info_count: AtomicUsize,
    warn_count: AtomicUsize,
    error_count: AtomicUsize,
    critical_count: AtomicUsize,
}
```

## 8. 总结

slog 的日志级别判断机制基于以下核心原则：

1. **级别层次**：数字越小，级别越高
2. **过滤逻辑**：只输出级别小于等于过滤器级别的日志
3. **性能优化**：通过 `log_enabled!` 和 `is_enabled` 避免不必要的计算
4. **灵活配置**：支持静态、动态和运行时配置
5. **结构化输出**：通过键值对提供丰富的上下文信息

这种设计使得 slog 能够在不同环境下提供合适的日志输出，既保证了开发时的调试便利性，又确保了生产环境的性能。