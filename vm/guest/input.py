#!/usr/bin/env python3
"""Runs in the VM. Sends input through Gamescope's libei socket, as Anchor would: [move X Y] [click] [key NAME] [hold NAME] ..."""
import ctypes as C, os, select, sys, time

ei = C.CDLL("libei.so.1")
P, D = C.c_void_p, C.c_double
for name, result, *args in [
    ("ei_new_sender", P, P), ("ei_configure_name", None, P, C.c_char_p), ("ei_setup_backend_socket", C.c_int, P, C.c_char_p),
    ("ei_get_fd", C.c_int, P), ("ei_dispatch", None, P), ("ei_get_event", P, P), ("ei_event_get_type", C.c_int, P),
    ("ei_event_get_seat", P, P), ("ei_event_get_device", P, P), ("ei_event_unref", P, P), ("ei_device_ref", P, P),
    ("ei_device_get_name", C.c_char_p, P), ("ei_device_has_capability", C.c_bool, P, C.c_int), ("ei_now", C.c_uint64, P),
    ("ei_seat_has_capability", C.c_bool, P, C.c_int), ("ei_device_start_emulating", None, P, C.c_uint32),
    ("ei_device_stop_emulating", None, P), ("ei_device_frame", None, P, C.c_uint64),
    ("ei_device_pointer_motion_absolute", None, P, D, D), ("ei_device_pointer_motion", None, P, D, D),
    ("ei_device_button_button", None, P, C.c_uint32, C.c_bool), ("ei_device_keyboard_key", None, P, C.c_uint32, C.c_bool),
]:
    f = getattr(ei, name); f.restype = result; f.argtypes = args
CAPS = {"pointer": 1, "absolute": 2, "keyboard": 4, "touch": 8, "scroll": 16, "button": 32}
CONNECT, DISCONNECT, SEAT, DEVICE, RESUMED = 1, 2, 3, 5, 8

KEYS = {"shift": 42, "esc": 1, "tab": 15, "enter": 28, "space": 57, "up": 103, "left": 105, "right": 106, "down": 108}

ctx = ei.ei_new_sender(None)
ei.ei_configure_name(ctx, b"anchor-test")
path = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/run/user/1000"), "gamescope-0-ei")
if ei.ei_setup_backend_socket(ctx, path.encode()):
    sys.exit("cannot connect to " + path)
devices = []
end = time.time() + 2
while not devices and time.time() < end:
    select.select([ei.ei_get_fd(ctx)], [], [], 0.2)
    ei.ei_dispatch(ctx)
    while event := ei.ei_get_event(ctx):
        kind = ei.ei_event_get_type(event)
        if kind == DISCONNECT:
            sys.exit("refused")
        if kind == SEAT:
            seat = ei.ei_event_get_seat(event)
            offered = [v for v in CAPS.values() if ei.ei_seat_has_capability(seat, v)]
            ei.ei_seat_bind_capabilities(P(seat), *map(C.c_int, offered), P(None))
        if kind == RESUMED:
            device = ei.ei_device_ref(ei.ei_event_get_device(event))
            caps = {n for n, v in CAPS.items() if ei.ei_device_has_capability(device, v)}
            devices.append((device, caps))
            print("device", ei.ei_device_get_name(device).decode(), sorted(caps))
        ei.ei_event_unref(event)


def use(cap, *steps, pause=0.08):
    device = next((d for d, caps in devices if cap in caps), None)
    if device is None:
        sys.exit("no device for " + cap)
    ei.ei_device_start_emulating(device, 1)
    for step in steps:
        step(device)
        ei.ei_device_frame(device, ei.ei_now(ctx))
        ei.ei_dispatch(ctx)
        time.sleep(pause)
    ei.ei_device_stop_emulating(device)
    ei.ei_dispatch(ctx)


args = sys.argv[1:]
while args:
    action = args.pop(0)
    if action == "move":
        x, y = float(args.pop(0)), float(args.pop(0))
        use("absolute", lambda d: ei.ei_device_pointer_motion_absolute(d, x, y))
    elif action == "click":
        use("button", lambda d: ei.ei_device_button_button(d, 0x110, True), lambda d: ei.ei_device_button_button(d, 0x110, False))
    elif action in ("key", "hold"):
        name = args.pop(0)
        code = KEYS.get(name) or sys.exit(f"unknown key {name}; known: {' '.join(KEYS)}")
        use("keyboard", lambda d: ei.ei_device_keyboard_key(d, code, True), lambda d: ei.ei_device_keyboard_key(d, code, False),
            pause=1.5 if action == "hold" else 0.08)
    else:
        sys.exit("unknown action " + action)
time.sleep(0.2)
