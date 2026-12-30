/* Local x64 darktable 5.8.0 Lua 5.4 entry. Read-only XMP metadata, host XML
 * and (in the companion code) a GTK-thread copy of live editing parameters.
 * The host's own GLib releases its strings. No DB handles or file paths.
 * SPDX-License-Identifier: GPL-3.0-or-later */
#include "common.h"
__declspec(dllexport) int ccre_snapshot(lua_State *L) {
    IntFn check=(IntFn)resolve(L"lua54.dll","luaL_checkinteger");
    PushFn push=(PushFn)resolve(L"lua54.dll","lua_pushstring");
    SnapshotFn read=(SnapshotFn)resolve(L"libdarktable.dll","dt_exif_xmp_read_string");
    FreeFn release=(FreeFn)resolve(L"libglib-2.0-0.dll","g_free");
    OrderFn order=(OrderFn)resolve(L"libdarktable.dll","dt_ioppr_get_iop_order_list");
    TextFn text=(TextFn)resolve(L"libdarktable.dll","dt_ioppr_serialize_text_iop_order_list");
    FreeFn destroy=(FreeFn)resolve(L"libdarktable.dll","dt_ioppr_iop_order_list_free");
    if (!check || !push || !read || !release || !order || !text || !destroy) return 0;
    int64_t id=check(L,1);
    if (id<1 || id>INT32_MAX) return 0;
    char *xml=read((int32_t)id);
    if (!xml) return 0;
    push(L,xml);
    release(xml);
    void *list=order((int32_t)id,0);
    if (!list) return 1;
    char *names=text(list);
    destroy(list);
    if (!names) return 1;
    push(L,names);
    release(names);
    return 2;
}
