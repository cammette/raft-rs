#!/usr/bin/env python3
"""
Rust slog 日志级别判断逻辑演示
这个 Python 程序模拟了 slog 的日志级别判断机制
"""

from enum import IntEnum
import time
import os

class Level(IntEnum):
    """日志级别枚举，数字越小级别越高"""
    CRITICAL = 1
    ERROR = 2
    WARNING = 3
    INFO = 4
    DEBUG = 5
    TRACE = 6
    
    @classmethod
    def from_str(cls, s: str):
        """从字符串创建级别"""
        level_map = {
            'critical': cls.CRITICAL,
            'error': cls.ERROR,
            'warning': cls.WARNING,
            'warn': cls.WARNING,
            'info': cls.INFO,
            'debug': cls.DEBUG,
            'trace': cls.TRACE,
        }
        return level_map.get(s.lower())

class LevelFilter:
    """日志级别过滤器"""
    
    def __init__(self, level: Level):
        self.level = level
    
    def should_log(self, message_level: Level) -> bool:
        """
        关键判断逻辑：消息级别必须小于等于过滤器级别
        数字越小，级别越高
        """
        return message_level.value <= self.level.value
    
    def log(self, level: Level, message: str):
        """输出日志"""
        if self.should_log(level):
            print(f"[{level.value}] {message}")

def expensive_operation():
    """模拟昂贵的操作"""
    time.sleep(0.01)  # 模拟耗时操作
    return "计算结果"

def main():
    print("=== Rust slog 日志级别判断逻辑演示 ===\n")
    
    # 测试不同的日志级别配置
    levels = [
        Level.TRACE,
        Level.DEBUG, 
        Level.INFO,
        Level.WARNING,
        Level.ERROR,
        Level.CRITICAL,
    ]
    
    for filter_level in levels:
        print(f"设置日志级别为: {filter_level.name} (数值: {filter_level.value})")
        print(f"输出规则: 只显示级别 <= {filter_level.value} 的日志")
        
        filter = LevelFilter(filter_level)
        
        # 测试所有级别的日志
        filter.log(Level.CRITICAL, "这是一条 CRITICAL 日志")
        filter.log(Level.ERROR, "这是一条 ERROR 日志")
        filter.log(Level.WARNING, "这是一条 WARNING 日志")
        filter.log(Level.INFO, "这是一条 INFO 日志")
        filter.log(Level.DEBUG, "这是一条 DEBUG 日志")
        filter.log(Level.TRACE, "这是一条 TRACE 日志")
        
        print()
    
    print("=== 环境变量配置示例 ===\n")
    
    # 模拟从环境变量读取日志级别
    env_levels = ["trace", "debug", "info", "warn", "error", "critical"]
    
    for env_level in env_levels:
        level = Level.from_str(env_level)
        if level:
            print(f"环境变量 LOG_LEVEL={env_level} -> 设置级别为 {level.name}")
            
            filter = LevelFilter(level)
            
            # 模拟实际应用中的日志输出
            filter.log(Level.INFO, "应用启动")
            filter.log(Level.DEBUG, "初始化数据库连接")
            filter.log(Level.TRACE, "数据库连接池状态检查")
            filter.log(Level.WARNING, "磁盘空间不足")
            filter.log(Level.ERROR, "数据库连接失败")
            
            print()
    
    print("=== 性能优化示例 ===\n")
    
    # 演示如何避免昂贵的计算
    filter = LevelFilter(Level.INFO)
    
    # 不好的做法：总是执行昂贵操作
    expensive_result = expensive_operation()
    filter.log(Level.DEBUG, f"昂贵操作结果: {expensive_result}")
    
    # 好的做法：先检查级别
    if filter.should_log(Level.DEBUG):
        expensive_result = expensive_operation()
        filter.log(Level.DEBUG, f"昂贵操作结果: {expensive_result}")
    else:
        print("DEBUG 级别未启用，跳过昂贵操作")
    
    print("\n=== 实际应用场景示例 ===\n")
    
    # 模拟 Web 应用的日志输出
    def handle_request(logger: LevelFilter, user_level: str, is_debug_mode: bool):
        """处理请求的示例函数"""
        
        # 根据用户级别决定日志级别
        if user_level == "admin":
            logger.log(Level.INFO, f"管理员用户登录: {user_level}")
        elif user_level == "user":
            logger.log(Level.DEBUG, f"普通用户登录: {user_level}")
        else:
            logger.log(Level.WARNING, f"未知用户类型: {user_level}")
        
        # 根据调试模式决定是否输出详细日志
        if is_debug_mode:
            logger.log(Level.DEBUG, "调试模式已启用")
            logger.log(Level.TRACE, "详细的调试信息")
        
        # 错误处理中的日志输出
        try:
            # 模拟可能出错的操作
            if user_level == "invalid":
                raise Exception("模拟错误")
            
            logger.log(Level.INFO, "请求处理成功")
            return "success"
            
        except Exception as e:
            logger.log(Level.ERROR, f"请求处理失败: {e}")
            return "error"
    
    # 测试不同配置下的日志输出
    test_configs = [
        (Level.TRACE, "admin", True),
        (Level.INFO, "user", False),
        (Level.WARNING, "invalid", False),
    ]
    
    for log_level, user_level, debug_mode in test_configs:
        print(f"配置: 日志级别={log_level.name}, 用户={user_level}, 调试模式={debug_mode}")
        logger = LevelFilter(log_level)
        result = handle_request(logger, user_level, debug_mode)
        print(f"结果: {result}")
        print()
    
    print("=== 总结 ===")
    print("1. 日志级别数字越小，级别越高")
    print("2. 只输出级别 <= 过滤器级别的日志")
    print("3. 使用 should_log() 检查避免不必要的计算")
    print("4. 支持从环境变量动态配置日志级别")
    print("5. 结构化日志提供丰富的上下文信息")

if __name__ == "__main__":
    main()