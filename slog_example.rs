use slog::{Drain, Logger, Level, LevelFilter, o, info, debug, warn, error, trace};
use slog_term::{FullFormat, TermDecorator};
use slog_async::Async;
use std::sync::Mutex;

fn main() {
    // 1. 创建日志输出器 (Drain)
    // 使用终端装饰器，支持颜色输出
    let decorator = TermDecorator::new().build();
    
    // 创建完整格式的日志输出器
    let drain = FullFormat::new(decorator)
        .build()
        .fuse();
    
    // 2. 设置日志级别过滤
    // 只输出 INFO 及以上级别的日志
    let drain = LevelFilter::new(drain, Level::Info).fuse();
    
    // 3. 使用异步输出提高性能
    let drain = Async::new(drain)
        .chan_size(4096)
        .overflow_strategy(slog_async::OverflowStrategy::Block)
        .build()
        .fuse();
    
    // 4. 创建根日志记录器
    let logger = Logger::root(drain, o!("version" => "1.0.0", "component" => "example"));
    
    // 5. 演示不同日志级别的输出
    println!("=== 日志级别演示 ===");
    
    // TRACE 级别 - 最详细的调试信息
    trace!(logger, "这是一条 TRACE 级别的日志"; "detail" => "非常详细的调试信息");
    
    // DEBUG 级别 - 调试信息
    debug!(logger, "这是一条 DEBUG 级别的日志"; "debug_info" => "调试相关信息");
    
    // INFO 级别 - 一般信息
    info!(logger, "这是一条 INFO 级别的日志"; "user_id" => 123, "action" => "login");
    
    // WARN 级别 - 警告信息
    warn!(logger, "这是一条 WARN 级别的日志"; "warning" => "磁盘空间不足", "available" => "1GB");
    
    // ERROR 级别 - 错误信息
    error!(logger, "这是一条 ERROR 级别的日志"; "error_code" => 500, "message" => "数据库连接失败");
    
    println!("\n=== 日志级别判断示例 ===");
    
    // 演示如何根据条件判断是否输出日志
    let user_level = "admin";
    let is_debug_mode = true;
    
    // 根据用户级别决定日志级别
    match user_level {
        "admin" => {
            info!(logger, "管理员用户登录"; "user" => user_level, "permissions" => "full");
        }
        "user" => {
            debug!(logger, "普通用户登录"; "user" => user_level, "permissions" => "limited");
        }
        _ => {
            warn!(logger, "未知用户类型"; "user" => user_level);
        }
    }
    
    // 根据调试模式决定是否输出详细日志
    if is_debug_mode {
        debug!(logger, "调试模式已启用"; "debug_level" => "verbose");
        trace!(logger, "详细的调试信息"; "stack_trace" => "调用栈信息");
    }
    
    // 错误处理中的日志输出
    let result: Result<i32, &str> = Err("模拟错误");
    match result {
        Ok(value) => {
            info!(logger, "操作成功"; "result" => value);
        }
        Err(e) => {
            error!(logger, "操作失败"; "error" => e, "retry_count" => 3);
        }
    }
    
    println!("\n=== 结构化日志示例 ===");
    
    // 使用结构化日志记录复杂数据
    let request_data = o!(
        "method" => "POST",
        "path" => "/api/users",
        "client_ip" => "192.168.1.100",
        "user_agent" => "Mozilla/5.0...",
        "request_id" => "req-12345"
    );
    
    info!(logger, "收到 HTTP 请求"; request_data);
    
    // 记录性能指标
    let start_time = std::time::Instant::now();
    std::thread::sleep(std::time::Duration::from_millis(100)); // 模拟处理时间
    let duration = start_time.elapsed();
    
    info!(logger, "请求处理完成"; 
        "duration_ms" => duration.as_millis(),
        "status" => 200,
        "response_size" => 1024
    );
    
    println!("\n=== 日志级别配置示例 ===");
    
    // 演示如何动态配置日志级别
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
    
    info!(logger, "日志级别已设置"; "level" => ?level, "env_var" => log_level);
    
    // 根据日志级别输出不同信息
    match level {
        Level::Trace => {
            trace!(logger, "TRACE 级别：输出所有日志信息");
        }
        Level::Debug => {
            debug!(logger, "DEBUG 级别：输出调试及以上级别信息");
        }
        Level::Info => {
            info!(logger, "INFO 级别：输出信息及以上级别信息");
        }
        Level::Warning => {
            warn!(logger, "WARNING 级别：只输出警告及以上级别信息");
        }
        Level::Error => {
            error!(logger, "ERROR 级别：只输出错误及以上级别信息");
        }
        Level::Critical => {
            error!(logger, "CRITICAL 级别：只输出严重错误信息");
        }
    }
}

// 自定义日志级别判断函数
fn should_log(level: Level, current_level: Level) -> bool {
    level.as_usize() >= current_level.as_usize()
}

// 条件日志输出示例
fn conditional_logging(logger: &Logger) {
    let current_level = Level::Info;
    
    // 使用自定义函数判断是否输出日志
    if should_log(Level::Debug, current_level) {
        debug!(logger, "这条 DEBUG 日志会被输出");
    } else {
        // 这条日志不会输出，因为当前级别是 INFO
        debug!(logger, "这条 DEBUG 日志不会被输出");
    }
    
    if should_log(Level::Warn, current_level) {
        warn!(logger, "这条 WARN 日志会被输出");
    }
}

// 性能优化的日志输出
fn performance_logging(logger: &Logger) {
    let expensive_operation = || {
        // 模拟昂贵的操作
        std::thread::sleep(std::time::Duration::from_millis(10));
        "计算结果"
    };
    
    // 使用 log_enabled! 宏检查日志级别，避免不必要的计算
    if log_enabled!(Level::Debug) {
        let result = expensive_operation();
        debug!(logger, "昂贵的操作结果"; "result" => result);
    }
    
    // 或者使用 is_enabled 方法
    if logger.is_enabled(Level::Debug) {
        let result = expensive_operation();
        debug!(logger, "另一个昂贵的操作结果"; "result" => result);
    }
}