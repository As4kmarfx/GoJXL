from PIL import Image
def run(src, outdir):
    out = outdir / (src.stem + "_bw.png")
    Image.open(src).convert("L").save(out)
    return out
