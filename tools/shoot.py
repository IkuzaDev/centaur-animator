import subprocess, sys, time
from PIL import Image
import io, os

DISP = ":99"

def shot(path="/tmp/s.png"):
    subprocess.run(["ffmpeg","-y","-loglevel","error","-f","x11grab",
                    "-video_size","1500x950","-i",DISP,"-frames:v","1",path], check=True)
    return path

def ocr(path):
    out = subprocess.run(["tesseract",path,"-","-l","ind+eng","--psm","11","tsv"],
                         capture_output=True, text=True).stdout
    words = []
    for line in out.splitlines()[1:]:
        p = line.split("\t")
        if len(p) < 12: continue
        try: conf = float(p[10])
        except: continue
        if conf < 60: continue
        x,y,w,h = int(p[6]),int(p[7]),int(p[8]),int(p[9])
        words.append((p[11].strip(), x+w//2, y+h//2))
    return words

def click(x,y):
    subprocess.run(["xdotool","mousemove",str(x),str(y),"click","1"],
                   env={**os.environ,"DISPLAY":DISP}, check=True)
    time.sleep(0.8)

def find(words, needle):
    n = needle.lower()
    for t,x,y in words:
        if n in t.lower(): return x,y
    return None

if __name__ == "__main__":
    p = shot(sys.argv[1] if len(sys.argv)>1 else "/tmp/s.png")
    for t,x,y in ocr(p)[:40]:
        print(f"{t:24s} {x:4d} {y:4d}")
