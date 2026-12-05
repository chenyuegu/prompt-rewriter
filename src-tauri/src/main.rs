// 发布构建隐藏控制台，调试构建保留以便看输出
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    prompt_rewriter::run()
}
