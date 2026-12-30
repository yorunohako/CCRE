/* SPDX-License-Identifier: GPL-3.0-or-later
 * Public 5.8.0 release ABI. Windows GNU x64 only (libwinpthread release build).
 * No headers or build toolchain are installed by CCRE. Layout sources in docs.
 * CCRE reads only under the GTK main context. Any unsupported build, mismatch,
 * missing module description or unrepresentable history must stop the preview.
 */
#pragma once
#include "layout58.h"
typedef int (*CurrentViewFn)(void);
typedef int (*CurrentImageFn)(const Develop58 *,int32_t);
typedef const Entry58 *(*ItemFn)(Develop58*,const char*);
typedef const Parameters58 *(*IntrospectionFn)(void);
typedef int (*LockFn)(void *);
typedef int (*IdleFn)(void *);
typedef unsigned (*AttachFn)(IdleFn, void *);
typedef void *(*DefaultFn)(void);
typedef int (*OwnerFn)(void *);
typedef int (*VersionFn)(void);
static const wchar_t dbin[]=L"libdarktable.dll";
static const wchar_t glib[]=L"libglib-2.0-0.dll";
static const wchar_t pthread[]=L"libwinpthread-1.dll";
static const wchar_t lua[]=L"lua54.dll";
typedef struct {
    HANDLE signal;
    volatile LONG refs,expired;
    int id;
    char issue[200];
    char *payload;
    size_t size,cap;
    char *order;
} Preview;
static int append(Preview *p,const char *s,size_t n) {
    if(n>16777216||p->size>16777216-n)return 0;
    if(p->size+n+1>p->cap){
        size_t cap=2*(p->size+n+1)+512;
        char *t=realloc(p->payload,cap);
        if(!t)return 0;
        p->payload=t;p->cap=cap;
    }
    memcpy(p->payload+p->size,s,n);p->size+=n;p->payload[p->size]=0;
    return 1;
}
static int line(Preview *p,const char *fmt,...){
    va_list va; va_start(va,fmt);
    char temp[512];
    int n=vsnprintf(temp,sizeof(temp),fmt,va);va_end(va);
    return n>0 && n<(int)sizeof(temp) && append(p,temp,(size_t)n);
}
static int reject(Preview *p,const char *fmt,...){
    va_list va; va_start(va,fmt);
    vsnprintf(p->issue,sizeof(p->issue),fmt,va);va_end(va);
    return 0;
}
static int valid_op(const char *op){
    size_t len=strnlen(op,20);
    if(!len||len>=20)return 0;
    for(size_t j=0;j<len;j++){
        char c=op[j];
        if(!((c>='a'&&c<='z')||(c>='0'&&c<='9')||c=='_'))return 0;
    }
    return 1;
}
static const Parameters58 *parameters58(const char *op){
    char name[48];
    if(!valid_op(op))return NULL;
    snprintf(name,sizeof(name),"lib%s.dll",op);
    HMODULE m=GetModuleHandleA(name);
    IntrospectionFn get=m?(IntrospectionFn)GetProcAddress(m,"get_introspection"):NULL;
    VersionFn version=m?(VersionFn)GetProcAddress(m,"dt_module_mod_version"):NULL;
    const Parameters58 *f=get?get():NULL;
    return f&&version&&version()==f->version&&f->bytes>0&&f->bytes<=1048576?f:NULL;
}
static Develop58 *app58(Preview *p){
    const Host58 *host=(const Host58 *)(uintptr_t)resolve(dbin,"darktable");
    CurrentViewFn view=(CurrentViewFn)resolve(dbin,"dt_view_get_current");
    CurrentImageFn current=(CurrentImageFn)resolve(dbin,"dt_dev_is_current_image");
    VersionFn blend=(VersionFn)resolve(dbin,"dt_develop_blend_version");
    if(!host||!view||!current||!blend||blend()!=15||host->threads<=0||host->threads>2048){
        reject(p,"unsupported host");return NULL;
    }
    if(view()!=2||!host->develop){reject(p,"inactive");return NULL;}
    Develop58 *d=host->develop;
    if(!current(d,p->id)||d->leaving){reject(p,"inactive");return NULL;}
    if(!d->attached||d->image.id!=p->id){reject(p,"incompatible layout");return NULL;}
    if(d->requested!=p->id){reject(p,"pending");return NULL;}
    if(d->updating||d->loading||d->reload){reject(p,"pending");return NULL;}
    return d;
}
static void release58(Preview *p){
    if(InterlockedDecrement(&p->refs))return;
    if(p->signal)CloseHandle(p->signal);
    free(p->payload);free(p->order);free(p);
}
static int capture58(Preview *p);
static int tick58(void *v){
    Preview *p=v;
    if(!InterlockedCompareExchange(&p->expired,0,0))capture58(p);
    SetEvent(p->signal);release58(p);return 0;
}
__declspec(dllexport) int ccre_live(lua_State *L){
    IntFn check=(IntFn)resolve(lua,"luaL_checkinteger");
    PushFn push=(PushFn)resolve(lua,"lua_pushstring");
    AttachFn attach=(AttachFn)resolve(glib,"g_idle_add");
    OwnerFn owner=(OwnerFn)resolve(glib,"g_main_context_is_owner");
    DefaultFn context=(DefaultFn)resolve(glib,"g_main_context_default");
    if(!check||!push||!attach||!owner||!context)return 0;
    int64_t id=check(L,1);
    if(id<1||id>INT32_MAX)return 0;
    Preview *p=calloc(1,sizeof(*p));
    if(!p)return 0;
    p->id=(int)id;p->refs=1;
    if(owner(context()))capture58(p);
    else {
        p->signal=CreateEventW(NULL,FALSE,FALSE,NULL);
        if(!p->signal){release58(p);return 0;}
        InterlockedIncrement(&p->refs);
        if(!attach(tick58,p)){release58(p);release58(p);return 0;}
        if(WaitForSingleObject(p->signal,1200)!=WAIT_OBJECT_0){
            InterlockedExchange(&p->expired,1);
            release58(p);push(L,"pending");return 1;
        }
    }
    if(p->issue[0]||!p->payload){push(L,p->issue[0]?p->issue:"failed");release58(p);return 1;}
    push(L,"ok");push(L,p->payload);push(L,p->order?p->order:"");
    release58(p);return 3;
}

