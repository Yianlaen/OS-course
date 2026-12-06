from pathlib import Path
import shutil

root = Path(__file__).resolve().parents[1]
answers = root / 'ans'
answers.mkdir(exist_ok=True)
for source in ('fs/eventfd.rs', 'fs/ramfs.rs', 'fs/util/mod.rs', 'syscall/eventfd.rs'):
    shutil.copyfile(root / 'src' / source, answers / source.replace('/', '_'))
