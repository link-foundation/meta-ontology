"""Extract a single ZIP already verified by the GitHub download action."""

import argparse
from pathlib import Path, PurePosixPath, PureWindowsPath
import shutil
import stat
import zipfile


def extract(downloads, destination):
    archives = list(downloads.iterdir())
    if len(archives) != 1 or archives[0].is_symlink() or not archives[0].is_file():
        raise ValueError(f"Expected one downloaded ZIP in {downloads}")
    destination = destination.absolute()
    root = destination.resolve()
    plan = []
    seen = set()
    with zipfile.ZipFile(archives[0]) as archive:
        for member in archive.infolist():
            name = member.filename
            path = PurePosixPath(name)
            kind = stat.S_IFMT(member.external_attr >> 16)
            if (not path.parts or path.is_absolute() or ".." in path.parts
                    or "\\" in name or PureWindowsPath(name).drive
                    or kind not in (0, stat.S_IFREG, stat.S_IFDIR)):
                raise ValueError(f"Unsafe artifact member: {name!r}")
            target = destination.joinpath(*path.parts)
            if (not target.resolve().is_relative_to(root)
                    or any(parent.is_symlink() for parent in (target, *target.parents))):
                raise ValueError(f"Unsafe artifact destination: {target}")
            key = path.as_posix().casefold()
            if key in seen or target.exists() and not (member.is_dir() and target.is_dir()):
                raise ValueError(f"Duplicate artifact destination: {target}")
            seen.add(key)
            plan.append((member, target))

        for member, target in plan:
            if member.is_dir():
                target.mkdir(parents=True, exist_ok=True)
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                with archive.open(member) as source, target.open("xb") as output:
                    shutil.copyfileobj(source, output, length=1024 * 1024)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("downloads", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    extract(args.downloads, args.destination)
