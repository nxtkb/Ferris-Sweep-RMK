"""Compare the port against the original ZMK keymap, matrix and pin map."""

import argparse
import re
import tomllib
from pathlib import Path


KEYS = {
    "BSPC": "Backspace", "LSHIFT": "LShift", "DEL": "Delete",
    "CAPS": "CapsLock", "PSCRN": "PrintScreen", "INS": "Insert",
    "PG_DN": "PageDown", "PG_UP": "PageUp",
    "DQT": "WM(Quote,LShift)", "LBKT": "LeftBracket", "RBKT": "RightBracket",
    "LBRC": "WM(LeftBracket,LShift)", "RBRC": "WM(RightBracket,LShift)",
    "LPAR": "WM(Kc9,LShift)", "RPAR": "WM(Kc0,LShift)", "SQT": "Quote",
    "FSLH": "Slash", "BSLH": "Backslash", "SEMI": "Semicolon",
    "COLON": "WM(Semicolon,LShift)", "UNDER": "WM(Minus,LShift)",
    "PLUS": "WM(Equal,LShift)", "PIPE": "WM(Backslash,LShift)",
    "QMARK": "WM(Slash,LShift)", "TILDE": "WM(Grave,LShift)",
    "C_MUTE": "AudioMute", "C_PREV": "MediaPrevTrack", "C_NEXT": "MediaNextTrack",
    "C_BRI_UP": "BrightnessUp", "C_BRI_DEC": "BrightnessDown",
    "C_VOL_UP": "AudioVolUp", "C_VOL_DN": "AudioVolDown", "C_PP": "MediaPlayPause",
}
KEYS.update({f"N{i}": f"Kc{i}" for i in range(10)})
KEYS.update({
    word: f"WM(Kc{i},LShift)"
    for i, word in enumerate(("EXCL", "AT", "HASH", "DLLR", "PRCNT", "CARET", "AMPS", "ASTRK"), 1)
})
MODS = {side + m.upper(): side + m for side in "LR" for m in ("Alt", "Ctrl", "Gui")}
LAYERS = {"WIN": 1, "RIG": 2, "LEF": 3, "MOUSE": 5}
BUTTONS = {"LCLK": 1, "RCLK": 2, "MCLK": 3, "MB4": 4, "MB5": 5}


def translate(binding, layer):
    kind, *args = binding
    if kind == "kp":
        return KEYS.get(args[0], args[0].title() if len(args[0]) > 1 else args[0])
    if kind == "trans":
        return "_"
    if kind == "ht":
        mod, tap = args
        return f"MT({tap},{MODS[mod]},HRM)"
    if kind == "lt":
        name, _ = args
        return f"LT({LAYERS[name]},Tab,Thumb)"
    if kind == "tog":
        return f"TG({LAYERS[args[0]]})"
    if kind == "mkp":
        return f"MouseBtn{BUTTONS[args[0]]}"
    if kind in ("mmv", "msc"):
        axis = args[0].split("_")[-1].title()
        return f"Mouse{'Wheel' if kind == 'msc' else ''}{axis}"
    if kind == "bt":
        return f"User{args[1]}" if args[0] == "BT_SEL" else "User7"
    return {
        "out": "User8", "bootloader": "No" if layer == 2 else "Bootloader",
        "default_report": "User15", "studio_unlock": "No", "soft_off": "User16",
    }[kind]


def verify(config, old_keymap, old_shield, old_pins):
    physical = [tuple(map(int, p)) for p in re.findall(r"\((\d+),(\d+)\)", config["layout"]["map"])]
    assert len(set(physical)) == len(physical) == 34

    blocks = re.findall(r"bindings\s*=\s*<\s*(&kp Q\b.*?|&kp N1\b.*?|&kp EXCL\b.*?|&kp F1\b.*?|&tog MOUSE\b.*?)\s*>;", old_keymap, re.S)
    assert len(blocks) == len(config["keymap"]["layer"]) == 6
    for i, (old, new_layer) in enumerate(zip(blocks, config["keymap"]["layer"])):
        new = re.findall(r"\w+\([^()]*\)|[^\s]+", new_layer["keys"])
        bindings = [f.split() for f in old.split("&")[1:]]
        expected = [translate(binding, i) for binding in bindings]
        assert len(new) == len(expected) == 34, (i, len(new), len(expected))
        for pos, actual, want in zip(physical, new, expected):
            assert actual.replace(" ", "") == want, (i, pos, actual, want)

    matrix = re.search(r"map\s*=\s*<(.*?)>;", old_shield, re.S)[1]
    scan_order = [int(i) for i in re.findall(r"RC\(0,(\d+)\)", matrix)]
    pro_micro = [int(i) for i in re.findall(r"&pro_micro\s+(\d+)\s+\(", old_shield)]
    connector = re.search(r"pro_micro: connector \{(.*?)\};", old_pins, re.S)[1]
    gpio = {int(i): f"P{port}_{int(pin):02}" for i, port, pin in
            re.findall(r"<(\d+)\s+0\s+&gpio([01])\s+(\d+)\s+0>", connector)}
    assert len(pro_micro) == 17
    assert sorted(scan_order) == list(range(34))
    wired = {}
    for side in [config["split"]["central"], config["split"]["peripheral"][0]]:
        pins = side["matrix"]
        assert pins["matrix_type"] == "direct_pin" and pins["direct_pin_low_active"]
        local = {(r + side["row_offset"], c + side["col_offset"]): pin
                 for r, row in enumerate(pins["direct_pins"]) for c, pin in enumerate(row) if pin != "_"}
        assert len(set(local.values())) == len(local) == 17
        wired.update(local)
    assert set(wired) == set(physical)
    for pos, scan in zip(physical, scan_order):
        expected_pin = gpio[pro_micro[scan % 17]]
        assert wired[pos] == expected_pin, (pos, wired[pos], expected_pin)
        assert (pos[1] < 5) == (scan < 17)

    assert config["behavior"]["tri_layer"] == {"upper": 2, "lower": 3, "adjust": 4}
    assert config["rmk"]["num_ble_profiles"] == 5
    assert len(config["keyboard"]["product_name"].encode("ascii")) <= 16


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("keymap", type=Path)
    parser.add_argument("shield", type=Path)
    parser.add_argument("connector", type=Path)
    args = parser.parse_args()
    config = tomllib.loads((Path(__file__).resolve().parents[1] / "keyboard.toml").read_text())
    verify(config, args.keymap.read_text(), args.shield.read_text(), args.connector.read_text())
    print("Verified 34 GPIO positions and 204 layer bindings against ZMK, including documented substitutions.")


if __name__ == "__main__":
    main()
