"""Runs in the VM. Prints the pointer's place and the keys held down, as the apps in Game Mode see them."""
import ctypes as C

x = C.CDLL("libX11.so.6")
x.XOpenDisplay.restype = C.c_void_p
x.XDefaultRootWindow.argtypes = [C.c_void_p]
x.XDefaultRootWindow.restype = C.c_ulong
display = C.c_void_p(x.XOpenDisplay(b":0"))
ids, numbers = [C.c_ulong() for _ in range(2)], [C.c_int() for _ in range(4)]
x.XQueryPointer(display, C.c_ulong(x.XDefaultRootWindow(display)), *map(C.byref, ids + numbers), C.byref(C.c_uint()))
held = (C.c_char * 32)()
x.XQueryKeymap(display, held)
keys = [i * 8 + b - 8 for i, byte in enumerate(held.raw) for b in range(8) if byte >> b & 1]
print(numbers[0].value, numbers[1].value, *keys)
