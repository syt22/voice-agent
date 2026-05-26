import whisper
import sys

def main():
    if len(sys.argv) < 2:
        print("Usage: python3 whisper.py <audio_path>")
        return

    audio_path = sys.argv[1]

    # 加载模型（base：速度和效果平衡）
    model = whisper.load_model("base")

    # 语音识别
    result = model.transcribe(
        audio_path,
        language="zh",
        initial_prompt="以下内容使用简体中文输出"
    )

    # 只输出纯文本（Rust会读取这个）
    print(result["text"].strip())

if __name__ == "__main__":
    main()