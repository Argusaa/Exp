from pathlib import Path
import subprocess


BASE_ADDRESS = 0x80400000
STEP = 0x20000
LINKER = Path("src/linker.ld")


def main():
    template = LINKER.read_text()
    apps = sorted(path.stem for path in Path("src/bin").glob("*.rs"))
    try:
        for app_id, app in enumerate(apps):
            address = BASE_ADDRESS + STEP * app_id
            LINKER.write_text(template.replace(hex(BASE_ADDRESS), hex(address)))
            subprocess.run(
                ["cargo", "build", "--bin", app, "--release"],
                check=True,
            )
            print(f"[build.py] application {app} start with address {hex(address)}")
    finally:
        LINKER.write_text(template)


if __name__ == "__main__":
    main()
