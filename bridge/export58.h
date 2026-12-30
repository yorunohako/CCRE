/* SPDX-License-Identifier: GPL-3.0-or-later
 * 5.8.0 release x86_64 Windows. Isolated, offscreen development only.
 * See src/develop/pixelpipe_{cache,hb}.h, colorspaces.h, mipmap_cache.h.
 * The opaque tail of a develop context or pixelpipe is host owned. */
#pragma once
#include "layout58.h"
typedef struct {int n; size_t used,peak,limit;void *parts[6];uint64_t calls;int last;uint64_t tests,hits;} Cache58;
typedef struct {int type; char file[512];void *profile;int intent;float headroom;} Encoding58;
typedef struct {void *module,*parent,*data,*blend;int enabled;} Piece58;
typedef struct {
    Cache58 cache;
    uint32_t obsolete;
    uint64_t runs;
    void *input;
    int iw,ih;
    float scale;
    int width,height;
    __declspec(align(16)) char descriptor[128],wb[64];
    void *profiles[4];
    float headroom;
    int window;
    Encoding58 screens[2];
    int format; unsigned serial;
    Encoding58 colorout,output;
    List58 *nodes;
    int changed,status,loading,input_changed;
    void *frame;
    float *pixels;
    int back_width,back_height;
} Pipe58;
typedef struct {int level,id,width,height;float scale;void *buf;int color,status;void *entry;} Raw58;
_Static_assert(sizeof(Cache58)==112 && sizeof(Encoding58)==536,"pixelpipe prefix");
_Static_assert(offsetof(Pipe58,nodes)==2544 && offsetof(Pipe58,pixels)==2576,"pixelpipe ABI");
_Static_assert(offsetof(Raw58,buf)==24,"mip ABI");
typedef struct {
    int (*init)(int,char**,int,int,void*);
    void (*cleanup)(void);
    int (*film_new)(void*,const char*);
    void (*film_cleanup)(void*);
    int (*image_import)(int,const char*,int,int);
    int (*develop_blend_version)(void);
    void (*dev_init)(Develop58*,int);
    void (*dev_load_image)(Develop58*,int);
    void (*dev_cleanup)(Develop58*);
    void (*mipmap_cache_get_with_caller)(Raw58*,int,int,int,char,const char*,int);
    void (*mipmap_cache_release_with_caller)(Raw58*,const char*,int);
    void (*ioppr_resync_modules_order)(Develop58*);
    void *(*iop_get_module_by_op_priority)(List58*,const char*,int);
    int (*dev_pixelpipe_init_export)(Pipe58*,int,int,int,int);
    void (*dev_pixelpipe_cleanup)(Pipe58*);
    void (*dev_pixelpipe_cache_cleanup)(Pipe58*);
    int (*dev_pixelpipe_cache_init)(Pipe58*,int,size_t,int);
    void (*dev_pixelpipe_set_icc)(Pipe58*,int,const char*,int);
    void (*dev_pixelpipe_set_input)(Pipe58*,Develop58*,void*,int,int,float);
    void (*dev_pixelpipe_create_nodes)(Pipe58*,Develop58*);
    void (*dev_pixelpipe_synch_all)(Pipe58*,Develop58*);
    void (*dev_pixelpipe_synch_top)(Pipe58*,Develop58*);
    void (*dev_pixelpipe_get_dimensions)(Pipe58*,Develop58*,int,int,int*,int*);
    int (*dev_pixelpipe_process_no_gamma)(Pipe58*,Develop58*,int,int,int,int,float);
    int (*opencl_running)(void);
} Api58;
static int bind58(HMODULE lib,Api58 *api){
#define ENTRY(key) do{ FARPROC v=GetProcAddress(lib,"dt_" #key);if(!v)return 0;memcpy(&api->key,&v,sizeof(v)); }while(0)
    ENTRY(init);ENTRY(cleanup);ENTRY(film_new);ENTRY(film_cleanup);
    ENTRY(image_import);ENTRY(develop_blend_version);ENTRY(dev_init);ENTRY(dev_load_image);ENTRY(dev_cleanup);
    ENTRY(mipmap_cache_get_with_caller);ENTRY(mipmap_cache_release_with_caller);
    ENTRY(ioppr_resync_modules_order);ENTRY(iop_get_module_by_op_priority);
    ENTRY(dev_pixelpipe_init_export);ENTRY(dev_pixelpipe_cleanup);
    ENTRY(dev_pixelpipe_cache_cleanup);ENTRY(dev_pixelpipe_cache_init);ENTRY(dev_pixelpipe_set_icc);
    ENTRY(dev_pixelpipe_set_input);ENTRY(dev_pixelpipe_create_nodes);ENTRY(dev_pixelpipe_synch_all);
    ENTRY(dev_pixelpipe_synch_top);ENTRY(dev_pixelpipe_get_dimensions);ENTRY(dev_pixelpipe_process_no_gamma);
#undef ENTRY
    FARPROC v=GetProcAddress(lib,"dt_opencl_running");
    memcpy(&api->opencl_running,&v,sizeof(v));
    return api->develop_blend_version()==15;
}
