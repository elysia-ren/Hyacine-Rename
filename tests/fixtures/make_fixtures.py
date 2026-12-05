# make_fixtures.py —— 生成 EXIF/ID3 测试夹具（无反斜杠内容，Write 工具写入）
import struct, os

os.makedirs("fixtures", exist_ok=True)

# ---- JPEG + EXIF DateTimeOriginal="2024:03:15 09:30:00" ----
tiff = b"II" + struct.pack("<H", 42) + struct.pack("<I", 8)
# IFD0: 1 entry → ExifIFD 指针（tag 0x8769, LONG, count 1, value=26）
ifd0 = struct.pack("<H", 1) + struct.pack("<HHI", 0x8769, 4, 1) + struct.pack("<I", 26) + struct.pack("<I", 0)
tiff += ifd0  # 8..26
# Exif IFD: 1 entry → DateTimeOriginal（tag 0x9003, ASCII, count 20, offset 44）
exif_ifd = struct.pack("<H", 1) + struct.pack("<HHI", 0x9003, 2, 20) + struct.pack("<I", 44) + struct.pack("<I", 0)
tiff += exif_ifd  # 26..44
dt = b"2024:03:15 09:30:00\x00"
tiff += dt  # 44..64
assert len(tiff) == 64, len(tiff)

payload = b"Exif\x00\x00" + tiff
app1 = b"\xff\xe1" + struct.pack(">H", len(payload) + 2) + payload
jpg = b"\xff\xd8" + app1 + b"\xff\xd9"
with open("fixtures/test_exif.jpg", "wb") as f:
    f.write(jpg)
print("test_exif.jpg:", len(jpg), "bytes")

# 无 EXIF 的对照图
jpg_plain = b"\xff\xd8" + b"\xff\xd9"
with open("fixtures/plain.jpg", "wb") as f:
    f.write(jpg_plain)

# ---- MP3 + ID3v1 ----
mp3 = b"A" * 100
tag = b"TAG"
title = b"Demo Song".ljust(30, b"\x00")
artist = b"Test Artist".ljust(30, b"\x00")
album = b"Test Album".ljust(30, b"\x00")
year = b"2023"
comment = b"\x00" * 28
zero = b"\x00"
track = b"\x07"
genre = b"\xff"
mp3 += tag + title + artist + album + year + comment + zero + track + genre
with open("fixtures/test_id3.mp3", "wb") as f:
    f.write(mp3)
print("test_id3.mp3:", len(mp3), "bytes")

# ---- MP3 + ID3v2.3（TIT2/TPE1）----
frames = b""
for fid, text in [(b"TIT2", "V2 Title"), (b"TPE1", "V2 Artist")]:
    payload = b"\x00" + text.encode("latin-1")  # enc 0 latin1
    frames += fid + struct.pack(">I", len(payload)) + b"\x00\x00" + payload
v2body = frames
v2header = b"ID3" + b"\x03\x00" + b"\x00" + struct.pack(
    "BBBB", (len(v2body) >> 21) & 0x7F, (len(v2body) >> 14) & 0x7F,
    (len(v2body) >> 7) & 0x7F, len(v2body) & 0x7F)
mp3v2 = v2header + v2body + b"\xff\xfb" + b"\x00" * 50
with open("fixtures/test_id3v2.mp3", "wb") as f:
    f.write(mp3v2)
print("test_id3v2.mp3:", len(mp3v2), "bytes")
