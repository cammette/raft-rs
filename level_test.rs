// 这是一个简化的 slog 日志级别判断逻辑演示
// 实际使用时需要完整的 slog 库

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
enum Level {
    Critical = 1,
    Error = 2,
    Warning = 3,
    Info = 4,
    Debug = 5,
    Trace = 6,
}

impl Level {
    fn as_usize(self) -> usize {
        self as usize
    }
    
    fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "critical" => Some(Level::Critical),
            "error" => Some(Level::Error),
            "warning" | "warn" => Some(Level::Warning),
            "info" => Some(Level::Info),
            "debug" => Some(Level::Debug),
            "trace" => Some(Level::Trace),
            _ => None,
        }
    }
}

struct LevelFilter {
    level: Level,
}

impl LevelFilter {
    fn new(level: Level) -> Self {
        Self { level }
    }
    
    fn should_log(&self, message_level: Level) -> bool {
        // 关键判断逻辑：消息级别必须小于等于过滤器级别
        message_level.as_usize() <= self.level.as_usize()
    }
    
    fn log(&self, level: Level, message: &str) {
        if self.should_log(level) {
            println!("[{}] {}", level.as_usize(), message);
        }
    }
}

fn main() {
    println!("=== slog 日志级别判断逻辑演示 ===\n");
    
    // 测试不同的日志级别配置
    let levels = [
        Level::Trace,
        Level::Debug, 
        Level::Info,
        Level::Warning,
        Level::Error,
        Level::Critical,
    ];
    
    for filter_level in levels {
        println!("设置日志级别为: {:?} (数值: {})", filter_level, filter_level.as_usize());
        println!("输出规则: 只显示级别 <= {} 的日志", filter_level.as_usize());
        
        let filter = LevelFilter::new(filter_level);
        
        // 测试所有级别的日志
        filter.log(Level::Critical, "这是一条 CRITICAL 日志");
        filter.log(Level::Error, "这是一条 ERROR 日志");
        filter.log(Level::Warning, "这是一条 WARNING 日志");
        filter.log(Level::Info, "这是一条 INFO 日志");
        filter.log(Level::Debug, "这是一条 DEBUG 日志");
        filter.log(Level::Trace, "这是一条 TRACE 日志");
        
        println!();
    }
    
    println!("=== 环境变量配置示例 ===\n");
    
    // 模拟从环境变量读取日志级别
    let env_levels = ["trace", "debug", "info", "warn", "error", "critical"];
    
    for env_level in env_levels {
        if let Some(level) = Level::from_str(env_level) {
            println!("环境变量 LOG_LEVEL={} -> 设置级别为 {:?}", env_level, level);
            
            let filter = LevelFilter::new(level);
            
            // 模拟实际应用中的日志输出
            filter.log(Level::Info, "应用启动");
            filter.log(Level::Debug, "初始化数据库连接");
            filter.log(Level::Trace, "数据库连接池状态检查");
            filter.log(Level::Warn, "磁盘空间不足");
            filter.log(Level::Error, "数据库连接失败");
            
            println!();
        }
    }
    
    println!("=== 性能优化示例 ===\n");
    
    // 演示如何避免昂贵的计算
    let filter = LevelFilter::new(Level::Info);
    
    // 不好的做法：总是执行昂贵操作
    let expensive_result = expensive_operation();
    filter.log(Level::Debug, &format!("昂贵操作结果: {}", expensive_result));
    
    // 好的做法：先检查级别
    if filter.should_log(Level::Debug) {
        let expensive_result = expensive_operation();
        filter.log(Level::Debug, &format!("昂贵操作结果: {}", expensive_result));
    } else {
        println!("DEBUG 级别未启用，跳过昂贵操作");
    }
    
    println!("\n=== 总结 ===");
    println!("1. 日志级别数字越小，级别越高");
    println!("2. 只输出级别 <= 过滤器级别的日志");
    println!("3. 使用 should_log() 检查避免不必要的计算");
    println!("4. 支持从环境变量动态配置日志级别");
}

fn expensive_operation() -> String {
    // 模拟昂贵的操作
    std::thread::sleep(std::time::Duration::from_millis(10));
    "计算结果".to_string()
}