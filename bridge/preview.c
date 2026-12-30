/* SPDX-License-Identifier: GPL-3.0-or-later
 * Offscreen CPU or OpenCL darktable export context, 5.8.0 x64 Windows.
 * One private copy per edit revision. Two sizes keep independent caches.
 * Input contains no path, XMP, executable command, or user-supplied module.
 * Host layout failure ends this process. The parent owns the scratch space.
 */
#define WIN32_LEAN_AND_MEAN
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <math.h>
#include <wchar.h>
#include <ctype.h>
#include "export58.h"

#define CHECK(ok) do { if(!(ok)) return 0; } while(0)
#define SLOT 262144
#define LIMIT 4096
typedef union { __declspec(align(64)) unsigned char mem[SLOT]; Pipe58 pipe; } Storage;
typedef struct {
    Storage storage;
    Piece58 *scale_node;
    int side,width,height;
    float scale;
} View;
typedef struct {
    unsigned long long seq;
    unsigned side,end,priority,enabled,opacity;
    char extension[12];
    unsigned char params[132];
} Input;
static HANDLE wire;
static Api58 api;
static char root[LIMIT];
static int gpu,roll;
static __declspec(align(64)) unsigned char film[SLOT],context[SLOT];
static Develop58 *const dev=(Develop58 *)context;
static View draft,full;
static Raw58 raw;
static Entry58 *top;
static unsigned long long revision;
static char extension[12];
static unsigned char *rgba;
static size_t capacity;
static int transmit(const void *src,DWORD bytes){
    while(bytes){
        DWORD sent=0;
        CHECK(WriteFile(wire,src,bytes,&sent,NULL)&&sent>0&&sent<=bytes);
        bytes-=sent;src=(const char*)src+sent;
    }
    return 1;
}
static int send_frame(unsigned width,unsigned height){
    const unsigned header[4]={0x31524343,gpu,width,height}; /* CCR1 */
    CHECK(transmit(header,sizeof(header)));
    return !width || transmit(rgba,4*width*height);
}
static int isolate(void){
    HANDLE self=GetCurrentProcess();
    CHECK(GetFileType(GetStdHandle(STD_INPUT_HANDLE))==FILE_TYPE_PIPE);
    HANDLE out=GetStdHandle(STD_OUTPUT_HANDLE);
    CHECK(GetFileType(out)==FILE_TYPE_PIPE);
    CHECK(DuplicateHandle(self,out,self,&wire,0,FALSE,DUPLICATE_SAME_ACCESS));
    CHECK(freopen("NUL","wb",stdout));
    CHECK(SetStdHandle(STD_OUTPUT_HANDLE,GetStdHandle(STD_ERROR_HANDLE)));
    SetErrorMode(SEM_FAILCRITICALERRORS|SEM_NOGPFAULTERRORBOX);
    return 1;
}
static int utf(char *dst,const wchar_t *src){
    return WideCharToMultiByte(CP_UTF8,WC_ERR_INVALID_CHARS,src,-1,dst,LIMIT,NULL,NULL)>0;
}
static int join(char *dest,const char *parent,const char *suffix){
    int n=snprintf(dest,LIMIT,"%s\\%s",parent,suffix);
    return n>0&&n<LIMIT;
}
static int private_dir(const wchar_t *name){
    return wcslen(name)==32&&wcsspn(name,L"0123456789abcdef")==32;
}
static int initialize(wchar_t **argv){
    wchar_t dir[LIMIT],dll[LIMIT];
    DWORD n=GetCurrentDirectoryW(LIMIT,dir);
    CHECK(n&&n<LIMIT&&utf(root,dir));
    wchar_t *p=wcsrchr(dir,L'\\');
    CHECK(p&&private_dir(p+1)&&private_dir(argv[2]));
    *p=0;
    CHECK(wcslen(dir)>11&&!_wcsicmp(dir+wcslen(dir)-11,L"\\Data\\Photo"));
    CHECK(GetFileAttributesW(L"session")!=INVALID_FILE_ATTRIBUTES);
    CHECK(wcslen(argv[1])<LIMIT-32&&wcslen(argv[1])>=7&&argv[1][1]==L':'&&argv[1][2]==L'\\');
    CHECK(!wcscmp(argv[3],L"cpu")||!wcscmp(argv[3],L"opencl"));
    int use=!wcscmp(argv[3],L"opencl");
    CHECK(SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32|LOAD_LIBRARY_SEARCH_USER_DIRS));
    CHECK(AddDllDirectory(argv[1]));
    CHECK(swprintf(dll,LIMIT,L"%ls\\libdarktable.dll",argv[1])>0);
    HMODULE lib=LoadLibraryExW(dll,NULL,LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR|LOAD_LIBRARY_SEARCH_DEFAULT_DIRS);
    CHECK(lib&&bind58(lib,&api));
    char bin[LIMIT],work[LIMIT],key[LIMIT],base[LIMIT];
    char exe[LIMIT],data[LIMIT],modules[LIMIT],locale[LIMIT],conf[LIMIT],temp[LIMIT],cache[LIMIT];
    CHECK(utf(bin,argv[1])&&utf(key,argv[2])&&utf(base,dir));
    CHECK(join(work,root,key)&&join(exe,bin,"darktable-cli.exe"));
    char *tail=strrchr(bin,'\\');
    CHECK(tail&&!_stricmp(tail,"\\bin"));*tail=0;
    CHECK(join(data,bin,"share\\darktable")&&join(modules,bin,"lib\\darktable")&&join(locale,bin,"share\\locale"));
    CHECK(join(conf,work,"settings")&&join(temp,work,"temp")&&join(cache,base,"Kernels"));
    char *args[]={exe,"--datadir",data,"--moduledir",modules,"--localedir",locale,
        "--library",":memory:","--configdir",conf,"--tmpdir",temp,"--cachedir",cache,
        "--conf","write_sidecar_files=never","--conf","ui/show_welcome_screen=false",
        "--conf","plugins/ai/auto_check_updates=false","--conf","lua/script_manager/check_update=false",
        "--conf","show_splash_screen=false","--conf","worker_threads=4","--conf","database/create_snapshot=never",
        "--conf","clplatform_amdacceleratedparallelprocessing=true","--conf",use?"opencl=true":"opencl=false",
        "--disable-opencl",NULL};
    int count=(int)(sizeof(args)/sizeof(*args))-1;
    if(use)args[--count]=NULL;
    CHECK(!api.init(count,args,0,0,NULL));
    gpu=use&&api.opencl_running&&api.opencl_running();
    if(use&&!gpu)return 0;
    typedef const Parameters58 *(*Descriptor)(void);
    HMODULE plugin=GetModuleHandleW(L"libcolorbalancergb.dll");
    CHECK(plugin);
    Descriptor get=(Descriptor)GetProcAddress(plugin,"get_introspection");
    const Parameters58 *param=get?get():NULL;
    CHECK(param&&param->version==5&&param->bytes==132);
    roll=api.film_new(film,root);
    CHECK(roll>0);
    return send_frame(0,0);
}
static int parse(char *line,Input *r){
    char hex[265];int len=-1;
    CHECK(sscanf(line,"%llu %u %u %u %u %11[a-zA-Z0-9] %264[0-9a-f]%n",&r->seq,&r->side,
        &r->end,&r->priority,&r->enabled,r->extension,hex,&len)==7);
    CHECK(len>0&&strlen(hex)==264);
    // Existing render clients omit the last field and request the entire layer.
    r->opacity=100;
    if(line[len]==' '){
        len++;
        const size_t digits=strspn(line+len,"0123456789");
        CHECK(digits>=1&&digits<=3);
        r->opacity=(unsigned)strtoul(line+len,NULL,10);
        CHECK(r->opacity<=100);
        len+=(int)digits;
    }
    CHECK(line[len]=='\n'&&!line[len+1]);
    CHECK(r->seq>0&&r->seq>=revision&&r->end>0&&r->end<1000000&&r->priority<=1000000&&r->enabled<=1);
    CHECK(r->side==480||r->side==640||r->side==960||r->side==1440||r->side==1920);
    for(size_t j=0;j<sizeof(r->params);j++){
        char pair[3]={hex[2*j],hex[2*j+1],0};
        r->params[j]=(unsigned char)strtoul(pair,NULL,16);
    }
    float p[32]; int mode;
    memcpy(p,r->params,sizeof(p));memcpy(&mode,r->params+128,sizeof(mode));
    CHECK(mode==1);
    for(int j=0;j<32;j++){
        if(j==1||j==7){CHECK(p[j]>=0.f&&p[j]<=.08f);}
        else if(j==2||j==8){CHECK(p[j]>=0.f&&p[j]<=360.f);}
        else if(j==17){CHECK(p[j]>=-1.f&&p[j]<=1.f);}
        else if(j==31){CHECK(p[j]>=-.5f&&p[j]<=.5f);}
        else {float v=(j==12||j==14)?1.f:(j==28||j==30)?.1845f:0.f;CHECK(p[j]==v);}
    }
    return 1;
}
static void release_view(View *v){
    if(v->side)api.dev_pixelpipe_cleanup(&v->storage.pipe);
    ZeroMemory(v,sizeof(*v));
}
static void release_image(void){
    if(!revision)return;
    release_view(&draft);release_view(&full);
    api.mipmap_cache_release_with_caller(&raw,__FILE__,__LINE__);
    api.dev_cleanup(dev);
    ZeroMemory(&raw,sizeof(raw));ZeroMemory(context,sizeof(context));
    top=NULL;revision=0;
}
static int load_image(const Input *r){
    if(r->seq!=revision){
        release_image();
        char filename[64],path[LIMIT];
        int count=snprintf(filename,sizeof(filename),"image-%llu.%s",r->seq,r->extension);
        CHECK(count>0&&count<sizeof(filename)&&join(path,root,filename));
        int id=api.image_import(roll,path,1,0);
        CHECK(id>0);
        api.dev_init(dev,0);
        api.dev_load_image(dev,id);
        CHECK(dev->image.id==id&&dev->end==(int)r->end&&dev->modules);
        List58 *it=dev->history;
        for(int j=1;j<dev->end;j++){CHECK(it);it=it->next;}
        CHECK(it&&it->value);
        top=it->value;
        CHECK(top->params&&top->enabled&&top->module);
        CHECK(!strncmp(top->op,"colorbalancergb",sizeof(top->op)));
        float chroma,contrast;
        memcpy(&chroma,r->params+17*sizeof(float),sizeof(chroma));
        memcpy(&contrast,r->params+31*sizeof(float),sizeof(contrast));
        const int adjusted=chroma!=0.f||contrast!=0.f;
        const char *expected=r->opacity==100
            ?(adjusted?"CCRE · 分色与影调":"CCRE · 分色")
            :(adjusted?"CCRE · 影调混合":"CCRE · 分色混合");
        CHECK(!strncmp(top->name,expected,sizeof(top->name)));
        CHECK(top->module==api.iop_get_module_by_op_priority(dev->modules,"colorbalancergb",r->priority));
        CHECK(!memcmp(top->params,r->params,132));
        api.mipmap_cache_get_with_caller(&raw,id,12,3,'r',__FILE__,__LINE__);
        CHECK(raw.id==id&&raw.level==12&&raw.buf&&raw.width>0&&raw.height>0&&raw.scale>0);
        api.ioppr_resync_modules_order(dev);
        revision=r->seq;strcpy(extension,r->extension);
    }
    CHECK(top&&top->priority==(int)r->priority&&dev->end==(int)r->end&&!strcmp(extension,r->extension));
    /* This edit lives exclusively in our temporary :memory: instance. */
    // The top step is our own private color balance layer. In v15 the
    // a uniform mix uses ENABLED | FLEXI, no mask forms, and no legacy channels.
    CHECK(top->blend);
    const unsigned char *settings=top->blend;
    unsigned mode,space,blend;
    memcpy(&mode,settings,4);memcpy(&space,settings+4,4);memcpy(&blend,settings+8,4);
    const unsigned uniform=1u|16u;
    CHECK((mode==0||mode==uniform)&&space==4&&blend==0x18);
    unsigned next=r->opacity==100?0:uniform;
    if(next&&mode!=next)memset((void*)(settings+68),0,320);
    float value=(float)r->opacity;
    memcpy((void*)settings,&next,4);
    memcpy((void*)(settings+16),&value,4);
    memcpy((void*)top->params,r->params,132);
    top->enabled=(int)r->enabled;
    return 1;
}
static int render(int side,int publish){
    View *v=side<=640?&draft:&full;
    Pipe58 *p=&v->storage.pipe;
    if(v->side!=side){
        release_view(v);
        CHECK(api.dev_pixelpipe_init_export(p,1,1,0x100,0));
        CHECK(p->cache.n>0&&p->cache.n<10);
        api.dev_pixelpipe_cache_cleanup(p);
        // Let the host allocate only active regions and enforce its normal
        // cache memory budget. The default two export buffers force a rerun.
        CHECK(api.dev_pixelpipe_cache_init(p,side>1440?12:20,0,8));
        api.dev_pixelpipe_set_icc(p,1,"",-1);
        api.dev_pixelpipe_set_input(p,dev,raw.buf,raw.width,raw.height,raw.scale);
        CHECK(p->input==raw.buf&&p->iw==raw.width&&p->ih==raw.height);
        api.dev_pixelpipe_create_nodes(p,dev);
        api.dev_pixelpipe_synch_all(p,dev);
        CHECK(p->nodes);
        api.dev_pixelpipe_get_dimensions(p,dev,p->iw,p->ih,&p->width,&p->height);
        CHECK(p->width>0&&p->height>0);
        void *final=api.iop_get_module_by_op_priority(dev->modules,"finalscale",0);
        int count=0;
        for(List58 *n=p->nodes;n;n=n->next){
            CHECK(++count<=4096&&n->value);Piece58 *piece=n->value;
            CHECK(piece->parent==p);
            if(final&&piece->module==final)v->scale_node=piece;
        }
        CHECK(v->scale_node);
        double scale=fmin(1.,(double)side/fmax(p->width,p->height));
        v->width=(int)floor(scale*p->width);v->height=(int)floor(scale*p->height);
        v->scale=(float)scale;
        v->side=side;
    }else{
        api.dev_pixelpipe_synch_top(p,dev);
    }
    const int w=v->width,h=v->height;
    CHECK(w>0&&w<=side&&h>0&&h<=side);
    v->scale_node->enabled=0; /* same early resize as the --hq false CLI */
    CHECK(!api.dev_pixelpipe_process_no_gamma(p,dev,0,0,w,h,v->scale));
    CHECK(p->pixels&&p->back_width==w&&p->back_height==h);
    if(!publish)return 1;
    const size_t total=(size_t)w*h*4;
    if(capacity<total){
        void *next=realloc(rgba,total);CHECK(next);
        rgba=next;capacity=total;
    }
    for(size_t k=0;k<total;k+=4){
        for(int j=0;j<3;j++){
            float q=p->pixels[k+j]*255.f+.5f;
            rgba[k+j]=q>=255.f?255:q>0.f?(unsigned char)q:0;
        }
        rgba[k+3]=255;
    }
    return send_frame(w,h);
}
int wmain(int argc,wchar_t **argv){
    if(argc!=4||!isolate()||!initialize(argv))return 2;
    char line[512];
    while(fgets(line,sizeof(line),stdin)){
        Input input={0};
        if(!parse(line,&input)||!load_image(&input)||!render((int)input.side,1))return 3;
        // Warm the small pipe once per photo, after delivering the full
        // preview. An already queued request always takes precedence.
        if(!draft.side&&input.side>=960){
            DWORD waiting=0;
            if(PeekNamedPipe(GetStdHandle(STD_INPUT_HANDLE),NULL,0,NULL,&waiting,NULL)&&!waiting){
                if(!render(480,0))return 4;
            }
        }
    }
    release_image();free(rgba);api.film_cleanup(film);
    api.cleanup();CloseHandle(wire);
    return 0;
}
