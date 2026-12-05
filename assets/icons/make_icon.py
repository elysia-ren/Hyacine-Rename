# make_icon.py —— 风堇.png → 多尺寸 Windows ICO + 应用 PNG 集
# 源图：assets/icons/hyacine.png（600x600 RGBA）
# 产物：assets/icons/hyacine.ico（Windows 安装器/资源用）
#       assets/icons/png/<size>.png（D16/tauri 风格图标规格）
from PIL import Image

src = Image.open("assets/icons/hyacine.png").convert("RGBA")

# Windows ICO 标准尺寸集
ico_sizes = [16, 24, 32, 48, 64, 128, 256]
src.save("assets/icons/hyacine.ico", format="ICO",
         sizes=[(s, s) for s in ico_sizes])

# 应用内/安装器用 PNG 集
import os
os.makedirs("assets/icons/png", exist_ok=True)
for s in [32, 128, 256, 512]:
    img = src.resize((s, s), Image.LANCZOS)
    img.save(f"assets/icons/png/{s}x{s}.png", format="PNG")

print("ico + png set generated")
