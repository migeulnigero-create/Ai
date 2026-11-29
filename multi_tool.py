#!/usr/bin/env python3
"""
All-in-One Multi-Tool (Türkçe Terminal Uygulaması)
Özellikler:
  1. YouTube / Instagram / TikTok / X Video & Ses İndirici (yt-dlp)
  2. File-to-File Dönüştürücü (MP4->MP3, MKV->MP4, MP4->GIF, PNG<->JPG<->WEBP, JSON<->CSV)
  3. Ağ & Güvenlik Araçları (Port Tarayıcı, IP/DNS, HTTP Header, Hash, Base64, Şifre Üretici)
  4. Dosya & Sistem Araçları (Klasör Düzenleyici, Duplicate Bulucu, QR Kod, Disk Özeti)

Gerekli Opsiyonel Paketler:
  pip install yt-dlp pillow qrcode
  (Medya dönüştürme için sistemde ffmpeg kurulu olmalıdır)
"""

import base64
import csv
import hashlib
import json
import os
import secrets
import shutil
import socket
import string
import subprocess
import sys
import urllib.parse
import urllib.request
from pathlib import Path


# ============================================================================
# YARDIMCI FONKSİYONLAR & RENKLER
# ============================================================================
class C:
    CYAN = "\033[96m"
    GREEN = "\033[92m"
    YELLOW = "\033[93m"
    RED = "\033[91m"
    BOLD = "\033[1m"
    RESET = "\033[0m"


def banner():
    os.system("cls" if os.name == "nt" else "clear")
    print(f"""{C.CYAN}{C.BOLD}
╔══════════════════════════════════════════════════════════════╗
║             ALL-IN-ONE MULTI-TOOL  (v2.0)                    ║
║   Video İndirici · File-to-File · Ağ & Güvenlik · Sistem     ║
╚══════════════════════════════════════════════════════════════╝{C.RESET}""")


def pause():
    input(f"\n{C.YELLOW}Devam etmek için Enter'a basın...{C.RESET}")


def check_cmd(cmd: str) -> bool:
    return shutil.which(cmd) is not None


def run_cmd(cmd_list):
    try:
        subprocess.run(cmd_list, check=True)
        return True
    except subprocess.CalledProcessError as e:
        print(f"{C.RED}[Hata] Komut başarısız oldu: {e}{C.RESET}")
        return False
    except FileNotFoundError:
        print(f"{C.RED}[Hata] '{cmd_list[0]}' sistemde bulunamadı!{C.RESET}")
        return False


def ensure_dir(path_str: str) -> Path:
    p = Path(path_str).expanduser().resolve()
    p.mkdir(parents=True, exist_ok=True)
    return p


# ============================================================================
# 1. VİDEO & SOSYAL MEDYA İNDİRİCİ (YouTube, Instagram, TikTok, X)
# ============================================================================
def menu_downloader():
    if not check_cmd("yt-dlp"):
        print(f"{C.RED}[!] 'yt-dlp' kurulu değil. Kurmak için: pip install yt-dlp{C.RESET}")
        pause()
        return

    out_dir = ensure_dir("downloads")
    while True:
        banner()
        print(f"""{C.BOLD}[1] VİDEO & SOSYAL MEDYA İNDİRİCİ (Kayıt: {out_dir}){C.RESET}
  1) YouTube Video İndir (En İyi Kalite MP4)
  2) YouTube Video İndir (Kalite Seçimli: 1080p / 720p / 480p)
  3) YouTube Sadece Ses İndir (MP3 - 320kbps)
  4) YouTube Playlist İndir (Video veya MP3)
  5) Instagram Reels / Video / Gönderi İndir
  6) TikTok / X (Twitter) Video İndir
  7) Video Formatlarını Listele (İndirmeden İncele)
  0) Ana Menüye Dön""")

        sec = input("\nSeçiminiz: ").strip()
        if sec == "0":
            break

        url = input("Video / Gönderi URL'si: ").strip()
        if not url:
            continue

        tmpl = str(out_dir / "%(title)s.%(ext)s")

        if sec == "1":
            run_cmd(["yt-dlp", "-f", "bv*+ba/b", "--merge-output-format", "mp4", "-o", tmpl, url])
        elif sec == "2":
            q = input("Maksimum çözünürlük (1080 / 720 / 480): ").strip() or "720"
            fmt = f"bv*[height<={q}]+ba/b[height<={q}]/b"
            run_cmd(["yt-dlp", "-f", fmt, "--merge-output-format", "mp4", "-o", tmpl, url])
        elif sec == "3":
            run_cmd(["yt-dlp", "-x", "--audio-format", "mp3", "--audio-quality", "0", "-o", tmpl, url])
        elif sec == "4":
            mode = input("Playlist formatı ([1] MP4 Video / [2] MP3 Ses): ").strip()
            pl_tmpl = str(out_dir / "%(playlist_title)s/%(playlist_index)s - %(title)s.%(ext)s")
            if mode == "2":
                run_cmd(["yt-dlp", "-x", "--audio-format", "mp3", "--yes-playlist", "-o", pl_tmpl, url])
            else:
                run_cmd(["yt-dlp", "-f", "bv*+ba/b", "--merge-output-format", "mp4", "--yes-playlist", "-o", pl_tmpl, url])
        elif sec == "5":
            print(f"{C.CYAN}Instagram içeriği indiriliyor...{C.RESET}")
            run_cmd(["yt-dlp", "--merge-output-format", "mp4", "-o", tmpl, url])
        elif sec == "6":
            run_cmd(["yt-dlp", "--merge-output-format", "mp4", "-o", tmpl, url])
        elif sec == "7":
            run_cmd(["yt-dlp", "-F", url])
        pause()


# ============================================================================
# 2. FILE-TO-FILE DÖNÜŞTÜRÜCÜ (FFmpeg + Pillow + JSON/CSV)
# ============================================================================
def menu_converter():
    while True:
        banner()
        print(f"""{C.BOLD}[2] FILE-TO-FILE DÖNÜŞTÜRÜCÜ{C.RESET}
  1) MP4 -> MP3 (Ses Çıkarma)
  2) Video -> Ses (WAV / M4A / OGG / FLAC)
  3) Video -> Video (MKV / AVI / WEBM / MOV -> MP4)
  4) Video -> GIF (FPS & Genişlik Ayarlı)
  5) Video Sıkıştır (Boyut Küçültme - H.264 CRF)
  6) Videodan Sesi Sil (Mute MP4)
  7) Video / Ses Kes (Başlangıç - Bitiş Saniyesi)
  8) Görsel Dönüştürücü (PNG <-> JPG <-> WEBP <-> ICO <-> BMP)
  9) Toplu Görsel Boyutlandırma (Klasördeki Tüm Resimler)
 10) JSON <-> CSV Dönüştürücü
  0) Ana Menüye Dön""")

        sec = input("\nSeçiminiz: ").strip()
        if sec == "0":
            break

        if sec in {"1", "2", "3", "4", "5", "6", "7"} and not check_cmd("ffmpeg"):
            print(f"{C.RED}[!] 'ffmpeg' sistemde kurulu değil! (Linux/Codespaces: sudo apt install ffmpeg){C.RESET}")
            pause()
            continue

        if sec == "1":
            inp = input("Giriş video yolu (örn. video.mp4): ").strip().strip('"')
            out = Path(inp).with_suffix(".mp3")
            br = input("Bitrate (128k / 192k / 320k) [192k]: ").strip() or "192k"
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-vn", "-ab", br, str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec == "2":
            inp = input("Giriş video/ses yolu: ").strip().strip('"')
            ext = input("Hedef format (wav / m4a / ogg / flac): ").strip().lower().lstrip(".")
            out = Path(inp).with_suffix(f".{ext}")
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-vn", str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec == "3":
            inp = input("Giriş video yolu (mkv/webm/avi/mov): ").strip().strip('"')
            out = Path(inp).with_name(Path(inp).stem + "_converted.mp4")
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-c:v", "libx264", "-c:a", "aac", str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec == "4":
            inp = input("Giriş video yolu: ").strip().strip('"')
            fps = input("FPS [12]: ").strip() or "12"
            width = input("Genişlik px [480]: ").strip() or "480"
            out = Path(inp).with_suffix(".gif")
            vf = f"fps={fps},scale={width}:-1:flags=lanczos"
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-vf", vf, str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec == "5":
            inp = input("Giriş video yolu: ").strip().strip('"')
            crf = input("Kalite CRF (18=yüksek, 28=küçük boyut) [26]: ").strip() or "26"
            out = Path(inp).with_name(Path(inp).stem + "_compressed.mp4")
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-vcodec", "libx264", "-crf", crf, str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec == "6":
            inp = input("Giriş video yolu: ").strip().strip('"')
            out = Path(inp).with_name(Path(inp).stem + "_muted.mp4")
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-c:v", "copy", "-an", str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec == "7":
            inp = input("Giriş medya yolu: ").strip().strip('"')
            start = input("Başlangıç (örn. 00:00:10 veya 10): ").strip()
            end = input("Bitiş (örn. 00:00:25 veya 25): ").strip()
            out = Path(inp).with_name(Path(inp).stem + "_cut" + Path(inp).suffix)
            if run_cmd(["ffmpeg", "-y", "-i", inp, "-ss", start, "-to", end, "-c", "copy", str(out)]):
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")

        elif sec in {"8", "9"}:
            try:
                from PIL import Image
            except ImportError:
                print(f"{C.RED}[!] Pillow kurulu değil. Kurmak için: pip install pillow{C.RESET}")
                pause()
                continue

            if sec == "8":
                inp = input("Giriş görsel yolu: ").strip().strip('"')
                fmt = input("Hedef format (png / jpg / webp / ico / bmp): ").strip().lower().lstrip(".")
                out = Path(inp).with_suffix(f".{fmt}")
                img = Image.open(inp)
                if fmt in {"jpg", "jpeg"} and img.mode in {"RGBA", "P"}:
                    img = img.convert("RGB")
                img.save(out)
                print(f"{C.GREEN}Dönüştürüldü: {out}{C.RESET}")
            else:
                folder = Path(input("Klasör yolu: ").strip().strip('"'))
                w = int(input("Hedef genişlik (px): ").strip())
                out_dir = folder / "resized"
                out_dir.mkdir(exist_ok=True)
                count = 0
                for f in folder.iterdir():
                    if f.suffix.lower() in {".png", ".jpg", ".jpeg", ".webp"}:
                        im = Image.open(f)
                        ratio = w / im.width
                        new_h = int(im.height * ratio)
                        im.resize((w, new_h), Image.Resampling.LANCZOS).save(out_dir / f.name)
                        count += 1
                print(f"{C.GREEN}{count} görsel '{out_dir}' içine kaydedildi.{C.RESET}")

        elif sec == "10":
            mode = input("[1] JSON -> CSV  |  [2] CSV -> JSON: ").strip()
            inp = Path(input("Giriş dosyası: ").strip().strip('"'))
            if mode == "1":
                data = json.loads(inp.read_text(encoding="utf-8"))
                if isinstance(data, list) and data:
                    out = inp.with_suffix(".csv")
                    with open(out, "w", newline="", encoding="utf-8") as f:
                        writer = csv.DictWriter(f, fieldnames=list(data[0].keys()))
                        writer.writeheader()
                        writer.writerows(data)
                    print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")
            else:
                out = inp.with_suffix(".json")
                with open(inp, "r", encoding="utf-8") as f:
                    rows = list(csv.DictReader(f))
                out.write_text(json.dumps(rows, ensure_ascii=False, indent=2), encoding="utf-8")
                print(f"{C.GREEN}Kaydedildi: {out}{C.RESET}")
        pause()


# ============================================================================
# 3. AĞ & GÜVENLİK ARAÇLARI
# ============================================================================
def menu_network_security():
    while True:
        banner()
        print(f"""{C.BOLD}[3] AĞ & GÜVENLİK ARAÇLARI{C.RESET}
  1) Hızlı TCP Port Tarayıcı (Hedef IP / Domain)
  2) Domain -> IP & DNS Çözümleme
  3) HTTP Başlık (Header) & Durum Kodu Analizi
  4) Güçlü Şifre Üretici
  5) Hash Hesaplayıcı (MD5 / SHA1 / SHA256 / SHA512 - Metin veya Dosya)
  6) Base64 & URL Encode / Decode
  0) Ana Menüye Dön""")

        sec = input("\nSeçiminiz: ").strip()
        if sec == "0":
            break

        if sec == "1":
            host = input("Hedef host (örn. scanme.nmap.org veya 127.0.0.1): ").strip()
            ports_str = input("Port aralığı (örn. 20-100 veya 80,443,8080) [20-100]: ").strip() or "20-100"
            ports = []
            if "-" in ports_str:
                a, b = map(int, ports_str.split("-"))
                ports = list(range(a, b + 1))
            else:
                ports = [int(x.strip()) for x in ports_str.split(",")]
            print(f"{C.CYAN}{host} taranıyor...{C.RESET}")
            for p in ports:
                s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                s.settimeout(0.4)
                if s.connect_ex((host, p)) == 0:
                    print(f"  {C.GREEN}[AÇIK] Port {p}{C.RESET}")
                s.close()

        elif sec == "2":
            domain = input("Domain (örn. github.com): ").strip()
            try:
                ip = socket.gethostbyname(domain)
                print(f"{C.GREEN}{domain} -> {ip}{C.RESET}")
            except Exception as e:
                print(f"{C.RED}Hata: {e}{C.RESET}")

        elif sec == "3":
            url = input("URL (https://...): ").strip()
            try:
                req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": "MultiTool/2.0"})
                with urllib.request.urlopen(req, timeout=8) as resp:
                    print(f"{C.GREEN}Durum: {resp.status} {resp.reason}{C.RESET}")
                    for k, v in resp.headers.items():
                        print(f"  {k}: {v}")
            except Exception as e:
                print(f"{C.RED}Hata: {e}{C.RESET}")

        elif sec == "4":
            length = int(input("Şifre uzunluğu [16]: ").strip() or "16")
            use_sym = input("Özel karakterler olsun mu? (e/h) [e]: ").strip().lower() != "h"
            pool = string.ascii_letters + string.digits + ("!@#$%^&*()-_=+" if use_sym else "")
            pw = "".join(secrets.choice(pool) for _ in range(length))
            print(f"{C.GREEN}Üretilen Şifre:{C.RESET} {pw}")

        elif sec == "5":
            mode = input("[1] Metin  |  [2] Dosya: ").strip()
            if mode == "1":
                data = input("Metin: ").encode("utf-8")
            else:
                data = Path(input("Dosya yolu: ").strip().strip('"')).read_bytes()
            for algo in ["md5", "sha1", "sha256", "sha512"]:
                h = hashlib.new(algo, data).hexdigest()
                print(f"  {C.CYAN}{algo.upper():<7}{C.RESET}: {h}")

        elif sec == "6":
            op = input("[1] B64 Encode  [2] B64 Decode  [3] URL Encode  [4] URL Decode: ").strip()
            txt = input("Metin: ")
            if op == "1":
                print(base64.b64encode(txt.encode()).decode())
            elif op == "2":
                print(base64.b64decode(txt.encode()).decode(errors="replace"))
            elif op == "3":
                print(urllib.parse.quote(txt))
            elif op == "4":
                print(urllib.parse.unquote(txt))
        pause()


# ============================================================================
# 4. DOSYA, QR KOD & SİSTEM ARAÇLARI
# ============================================================================
def menu_system_tools():
    while True:
        banner()
        print(f"""{C.BOLD}[4] DOSYA, QR KOD & SİSTEM ARAÇLARI{C.RESET}
  1) Klasör Düzenleyici (Uzantıya Göre Otomatik Sırala)
  2) Yinelenen (Duplicate) Dosya Bulucu (SHA256)
  3) QR Kod Oluşturucu (PNG + Terminal ASCII)
  4) Disk & Sistem Kullanım Özeti
  0) Ana Menüye Dön""")

        sec = input("\nSeçiminiz: ").strip()
        if sec == "0":
            break

        if sec == "1":
            target = Path(input("Düzenlenecek klasör yolu: ").strip().strip('"'))
            mapping = {
                "Videolar": {".mp4", ".mkv", ".avi", ".mov", ".webm"},
                "Muzikler": {".mp3", ".wav", ".flac", ".m4a", ".ogg"},
                "Resimler": {".png", ".jpg", ".jpeg", ".webp", ".gif", ".ico"},
                "Belgeler": {".pdf", ".docx", ".txt", ".csv", ".json", ".md"},
                "Arsivler": {".zip", ".rar", ".7z", ".tar", ".gz"},
            }
            moved = 0
            for item in target.iterdir():
                if item.is_file():
                    for folder, exts in mapping.items():
                        if item.suffix.lower() in exts:
                            dest_dir = target / folder
                            dest_dir.mkdir(exist_ok=True)
                            shutil.move(str(item), str(dest_dir / item.name))
                            moved += 1
                            break
            print(f"{C.GREEN}{moved} dosya kategorilere taşındı.{C.RESET}")

        elif sec == "2":
            target = Path(input("Taranacak klasör yolu: ").strip().strip('"'))
            seen = {}
            dups = []
            for f in target.rglob("*"):
                if f.is_file():
                    h = hashlib.sha256(f.read_bytes()).hexdigest()
                    if h in seen:
                        dups.append((f, seen[h]))
                    else:
                        seen[h] = f
            if not dups:
                print(f"{C.GREEN}Yinelenen dosya bulunamadı.{C.RESET}")
            else:
                for dup, orig in dups:
                    print(f"  {C.YELLOW}Kopya:{C.RESET} {dup}  ==  {orig}")

        elif sec == "3":
            data = input("QR koda yazılacak metin veya URL: ").strip()
            try:
                import qrcode
                qr = qrcode.QRCode(border=1)
                qr.add_data(data)
                qr.make(fit=True)
                qr.print_ascii(invert=True)
                out = Path("downloads/qrcode.png")
                out.parent.mkdir(exist_ok=True)
                qr.make_image(fill_color="black", back_color="white").save(out)
                print(f"{C.GREEN}QR Kod kaydedildi: {out}{C.RESET}")
            except ImportError:
                print(f"{C.RED}[!] 'qrcode' paketi yok. Kurmak için: pip install qrcode pillow{C.RESET}")

        elif sec == "4":
            total, used, free = shutil.disk_usage(".")
            gb = 1024 ** 3
            print(f"{C.CYAN}Disk Kullanımı:{C.RESET} {used/gb:.2f} GB / {total/gb:.2f} GB (Boş: {free/gb:.2f} GB)")
            print(f"{C.CYAN}Python:{C.RESET} {sys.version.split()[0]} | {C.CYAN}İşletim Sistemi:{C.RESET} {os.name}")
            print(f"{C.CYAN}yt-dlp:{C.RESET} {'Kurulu' if check_cmd('yt-dlp') else 'Yok'} | {C.CYAN}ffmpeg:{C.RESET} {'Kurulu' if check_cmd('ffmpeg') else 'Yok'}")
        pause()


# ============================================================================
# ANA MENÜ
# ============================================================================
def main():
    while True:
        banner()
        print(f"""
  {C.BOLD}1){C.RESET} Video & Sosyal Medya İndirici (YouTube, Instagram, TikTok, X)
  {C.BOLD}2){C.RESET} File-to-File Dönüştürücü (MP4->MP3, Video->GIF, Görsel, JSON<->CSV)
  {C.BOLD}3){C.RESET} Ağ & Güvenlik Araçları (Port Tarama, DNS, HTTP, Hash, Şifre, Base64)
  {C.BOLD}4){C.RESET} Dosya, QR Kod & Sistem Araçları (Klasör Düzenle, Duplicate, Disk)
  {C.BOLD}0){C.RESET} Çıkış
""")
        sec = input("Modül seçiniz: ").strip()
        if sec == "1":
            menu_downloader()
        elif sec == "2":
            menu_converter()
        elif sec == "3":
            menu_network_security()
        elif sec == "4":
            menu_system_tools()
        elif sec == "0":
            print(f"{C.GREEN}Görüşürüz!{C.RESET}")
            break


if __name__ == "__main__":
    main()
