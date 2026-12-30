/* SPDX-License-Identifier: GPL-3.0-or-later
 * Read the active *in-memory* history as darktable 5.8.0 would serialize it.
 * The Lua darkroom.display_image() getter saves history; do not poll it here.
 */
#include "common.h"
#include "api58.h"
typedef struct {
    List58 *points;
    int type;
    const int *point_size;
    float source[3];
    char name[128];
    int id,version;
} Form58;
typedef char *(*EscapeFn)(const char *,ptrdiff_t);
typedef int (*KindFn)(const List58 *);
static int hex(Preview *p,const void *src,size_t n){
    if(!src||n>1048576)return 0;
    const unsigned char *v=src;
    static const char digits[]="0123456789abcdef";
    char buf[2048];
    while(n){
        size_t cnt=n>sizeof(buf)/2?sizeof(buf)/2:n;
        for(size_t i=0;i<cnt;i++){
            unsigned byte=*v++;
            buf[i*2]=digits[byte>>4];buf[i*2+1]=digits[byte&15];
        }
        if(!append(p,buf,cnt*2))return 0;
        n-=cnt;
    }
    return 1;
}
static int name58(Preview *p,const char name[128],EscapeFn escape,FreeFn release){
    size_t n=strnlen(name,128);
    if(n==128||memchr(name,'\r',n)||memchr(name,'\n',n))return 0;
    char *value=escape(name,(ptrdiff_t)n);
    if(!value)return 0;
    int status=append(p,value,strlen(value));
    release(value);
    return status;
}
static int mask58(Preview *p,const Form58 *form,int index,EscapeFn escape,FreeFn release){
    if(!form||!form->point_size||*form->point_size<1||*form->point_size>1024)return 0;
    if(!line(p,"<rdf:li darktable:mask_num=\"%d\" darktable:mask_id=\"%d\" darktable:mask_type=\"%d\" darktable:mask_name=\"",index,form->id,form->type)
      ||!name58(p,form->name,escape,release)
      ||!line(p,"\" darktable:mask_version=\"%d\" darktable:mask_points=\"",form->version))return 0;
    int count=0;
    for(const List58 *q=form->points;q;q=q->next){
        if(++count>1000000||!hex(p,q->value,(size_t)*form->point_size))return 0;
    }
    return line(p,"\" darktable:mask_nb=\"%d\" darktable:mask_src=\"",count)
       &&hex(p,form->source,12)&&line(p,"\"/>");
}
static int row58(Preview *p,const Entry58 *e,int index,EscapeFn escape,FreeFn release){
    const Parameters58 *f=parameters58(e->op);
    if(!f||!e->module||!e->params||!e->blend||e->priority<0||e->priority>999999)
        return reject(p,"module: %.19s",e->op);
    return line(p,"<rdf:li darktable:num=\"%d\" darktable:operation=\"%s\" darktable:enabled=\"%d\" darktable:modversion=\"%d\" darktable:params=\"",index,e->op,!!e->enabled,f->version)
        &&hex(p,e->params,f->bytes)
        &&line(p,"\" darktable:multi_name=\"")
        &&name58(p,e->name,escape,release)
        &&line(p,"\" darktable:multi_name_hand_edited=\"%d\" darktable:multi_priority=\"%d\" darktable:blendop_version=\"15\" darktable:blendop_params=\"",!!e->named,e->priority)
        &&hex(p,e->blend,420)&&line(p,"\"/>");
}
static int copy58(Preview *p,const Develop58 *d){
    EscapeFn escape=(EscapeFn)resolve(glib,"g_markup_escape_text");
    FreeFn release=(FreeFn)resolve(glib,"g_free");
    TextFn order=(TextFn)resolve(dbin,"dt_ioppr_serialize_text_iop_order_list");
    KindFn kind=(KindFn)resolve(dbin,"dt_ioppr_get_iop_order_list_kind");
    if(!order||!kind||!release||!escape)return reject(p,"missing export");
    const List58 *node=d->order;
    int n=0;
    while(node){
        if(!node->value||++n>4096)return reject(p,"module order");
        node=node->next;
    }
    if(n<3)return reject(p,"pending");
    char *seq=order(d->order);
    if(!seq)return reject(p,"module order");
    size_t count=strnlen(seq,128*1024);
    if(count>7&&count<128*1024)p->order=_strdup(seq);
    release(seq);
    if(!p->order||strncmp(p->order,"rawprepare,0,",13)||strcmp(p->order+count-7,"gamma,0"))
        return reject(p,"module order");
    if(!line(p,"%d\n%d\n",d->end,kind(d->order)))return 0;
    const List58 *q=d->history;
    for(int i=0;i<d->end;i++,q=q->next){
        if(!q||!q->value)return reject(p,"history");
        const Entry58 *e=q->value;
        if(!valid_op(e->op))return reject(p,"module");
        int a=0;
        for(const List58 *g=e->forms;g;g=g->next){
            if(++a>100000||!mask58(p,g->value,i,escape,release))return reject(p,"mask");
        }
    }
    if(!line(p,"\n"))return 0;
    q=d->history;
    for(int i=0;i<d->end;i++,q=q->next){
        if(!row58(p,q->value,i,escape,release))return 0;
    }
    return 1;
}
static int capture58(Preview *p){
    Develop58 *d=app58(p);
    if(!d)return 0;
    if(!d->end||!d->history||!d->lock||!d->order)return reject(p,"pending");
    if(d->end<0||d->end>12000||d->order_version<0||d->order_version>10)return reject(p,"layout");
    ItemFn item=(ItemFn)resolve(dbin,"dt_dev_get_history_item");
    LockFn enter=(LockFn)resolve(pthread,"pthread_mutex_trylock");
    LockFn leave=(LockFn)resolve(pthread,"pthread_mutex_unlock");
    if(!item||!enter||!leave)return reject(p,"missing API");
    // Validate the published list against the host lookup before using the mutex.
    const Entry58 *anchor=item(d,"colorin");
    if(!anchor)return reject(p,"pending");
    const List58 *h=d->history;
    int steps=0;
    while(h&&h->value!=anchor&&steps++<12000)h=h->next;
    if(!h||h->value!=anchor||strcmp(anchor->op,"colorin"))return reject(p,"layout");
    if(enter(&d->lock)!=0)return reject(p,"pending");
    int ok=copy58(p,d);
    leave(&d->lock);
    if(!ok&&!p->issue[0])return reject(p,"history size or module");
    return ok;
}
