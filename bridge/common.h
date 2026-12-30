/* SPDX-License-Identifier: GPL-3.0-or-later */
#pragma once
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdint.h>
typedef struct lua_State lua_State;
typedef int64_t (*IntFn)(lua_State *, int);
typedef const char *(*PushFn)(lua_State *, const char *);
typedef char *(*SnapshotFn)(int32_t);
typedef void (*FreeFn)(void *);
typedef void *(*OrderFn)(int32_t, int);
typedef char *(*TextFn)(void *);
static FARPROC resolve(const wchar_t *library, const char *name) {
    HMODULE module=GetModuleHandleW(library);
    return module ? GetProcAddress(module, name) : NULL;
}

