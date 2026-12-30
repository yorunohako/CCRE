/* SPDX-License-Identifier: GPL-3.0-or-later
 * Public darktable 5.8.0 x64 Windows ABI prefixes for private bridge code. */
#pragma once
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdarg.h>
typedef struct Entry58 Entry58;
typedef struct List58 List58;
typedef struct {
    int api, version;
    const char *name;
    size_t bytes;
    void *field;
    size_t module_size,defaults;
} Parameters58;
struct List58 { void *value; List58 *next,*previous; };
struct Entry58 {
    void *module; int enabled; const void *params,*blend;
    char op[20]; int order,priority; char name[128]; int named;
    List58 *forms; int num,focus;
};
typedef struct {
    __declspec(align(16)) int meta[11];
    char tags[512]; int64_t shot;
    int corrections[59]; char camera[320]; int missing;
    char filename[256]; int dims[15]; int id,group; int64_t times[4]; int loader;
    __declspec(align(16)) char buffer[128];
    float color[18]; void *grid; size_t grid_bytes; int encoding[4];
    void *profile; int formats[3]; double location[3]; int harmony[8];
    uint16_t black[5]; int white_and_noise[12];
    __declspec(align(16)) float levels[16];
    float crop[4]; int aspect[2]; void *gain_and_cache[3]; int status[2];
} Image58;
typedef struct {
    int attached,leaving,sync;
    void *last; double previous[2]; int focus,sealed,updating,reload,loading,auto_save;
    double auto_time; int invalid; unsigned timestamp; void *current,*header,*preview;
    Image58 image;
    int requested,shot;
    void *lock;
    int end;
    List58 *history;
    int postponed; void *tail;
    int instance; List58 *modules,*all;
    int order_version; List58 *order;
} Develop58;
typedef struct {
    uint32_t flags; int threads,unmuted;
    void *modules,*order,*rules,*features,*noise,*config;
    Develop58 *develop;
} Host58;
_Static_assert(sizeof(void*)==8 && offsetof(Host58,develop)==64,"64-bit Windows only");
_Static_assert(offsetof(Develop58,image)==112 && offsetof(Image58,id)==1444,"image ABI");
_Static_assert(sizeof(Image58)==2016 && offsetof(Develop58,history)==2152,"develop ABI");
_Static_assert(offsetof(Entry58,forms)==192 && sizeof(Entry58)==208,"history ABI");

