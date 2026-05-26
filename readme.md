# voice-agent

一个基于 Rust + Python Whisper + DeepSeek API 的语音助手原型系统。

---

## 项目流程

音频文件（mp3 / wav）
→ Python Whisper（语音转文字）
→ Rust（调度与控制）
→ DeepSeek API（大模型）
→ AI 回复输出

---

## 功能

- 语音转文字（Whisper）
- Rust 调度 Python
- DeepSeek 大模型接入
- 返回大模型回复

---

## 环境依赖

### 系统依赖

sudo apt update
sudo apt install ffmpeg -y

---

### Python 依赖

pip3 install -U openai-whisper

---

## Rust 依赖

cargo build

---

## 环境变量

在项目根目录创建 .env 文件：

DEEPSEEK_API_KEY=your_api_key_here

---

## 项目结构

```text
rust-voice-assistant/
├── src/
│ ├── main.rs
│ ├── stt.rs
│ └── llm.rs
│
├── speech_to_text.py
├── audio.mp3
├── .env
├── Cargo.toml
└── README.md
```

---

## 运行方式

### 1. 准备音频

将人声音频文件 audio.mp3 放在项目根目录

---

### 2. 运行程序

cargo run

---

## 输出示例

识别结果：你好请问你是什么大模型?

AI 回复：
我是 DeepSeek 大语言模型...

---

## 工作流程

音频文件
→ Whisper（Python）
→ Rust 获取 stdout
→ DeepSeek API
→ AI 回复

---

## 注意事项

### 1. Whisper 模型首次运行会下载（约 139MB）

缓存位置：
~/.cache/whisper

---

### 2. 必须安装 ffmpeg

否则无法解析音频

---

### 3. .env 必须在项目根目录

否则 Rust 无法读取 API Key

---

### 4. Python 路径必须可用

确保 python3 命令可执行

---

## 后续升级方向

- 实现麦克风输入->生成语音文件->调用大模型的完整过程，而不是现在这样需要手动将语音音频放进文件夹里
- 完成多模型/多API的调用支持，支持API替换
- 为用户设计易于使用的UI前端，可以控制语音助手的开始/关闭、手动切换API、显示语音助手的输出
- 实现实时语音输入（常驻语音交互模式），即程序启动 → 持续监听语音输入 → 自动识别并回复 → 保持运行状态
