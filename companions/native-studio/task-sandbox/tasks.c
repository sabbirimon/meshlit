/* Freestanding built-in tasks. No libc, WASI, syscalls, imported memory or host functions. */
typedef unsigned int u32;
typedef unsigned char u8;
#define CAP 262144u
#define MAX_ITEMS 8192u
#define EXPORT(name) __attribute__((export_name(name)))
static union { u8 bytes[CAP]; double numbers[CAP / 8]; } input;
static double result[8];

EXPORT("input_ptr") u32 input_ptr(void) { return (u32)input.bytes; }
EXPORT("result_ptr") u32 result_ptr(void) { return (u32)result; }

static int whitespace(u32 cp) {
    return (cp >= 9 && cp <= 13) || cp == 32 || cp == 0x85 || cp == 0xa0 ||
           cp == 0x1680 || (cp >= 0x2000 && cp <= 0x200a) || cp == 0x2028 || cp == 0x2029 ||
           cp == 0x202f || cp == 0x205f || cp == 0x3000;
}
EXPORT("text_stats") int text_stats(u32 bytes) {
    if (bytes > CAP) return 0;
    u32 chars=0, words=0, lines=bytes ? 1 : 0, previous=0;
    int word=0;
    for (u32 i=0; i<bytes;) {
        u32 cp=input.bytes[i++], follow=0, minimum=0;
        if (cp>=0xf0 && cp<=0xf4) {cp&=7; follow=3; minimum=0x10000;}
        else if (cp>=0xe0 && cp<0xf0) {cp&=15; follow=2; minimum=0x800;}
        else if (cp>=0xc2 && cp<0xe0) {cp&=31; follow=1; minimum=0x80;}
        else if (cp>=0x80) return 0;
        if (follow>bytes-i) return 0;
        while (follow--) {
            u32 next=input.bytes[i++];
            if ((next & 0xc0)!=0x80) return 0;
            cp=(cp<<6)|(next&63);
        }
        if (cp<minimum || cp>0x10ffff || (cp>=0xd800 && cp<=0xdfff)) return 0;
        chars++;
        if (whitespace(cp)) word=0;
        else if (!word) {word=1; words++;}
        if (cp=='\r' || (cp=='\n' && previous!='\r') || cp==0x2028 || cp==0x2029) lines++;
        previous=cp;
    }
    result[0]=bytes; result[1]=chars; result[2]=words; result[3]=lines;
    return 1;
}

static u32 length_at(u32 at) { return input.bytes[at] | ((u32)input.bytes[at+1]<<8); }
static int equal(u32 a, u32 b, u32 len) {
    for (u32 i=0;i<len;i++) if(input.bytes[a+i]!=input.bytes[b+i]) return 0;
    return 1;
}
EXPORT("paired_scores") int paired_scores(u32 bytes, u32 rows) {
    if (bytes>CAP || !rows || rows>MAX_ITEMS) return 0;
    u32 off=0, base=0, cand=0, improved=0, regressed=0;
    for (u32 i=0;i<rows;i++) {
        if (bytes-off<6) return 0;
        u32 e=length_at(off), b=length_at(off+2), c=length_at(off+4); off+=6;
        if(e>2048 || b>2048 || c>2048 || e+b+c>bytes-off) return 0;
        int old=e==b && equal(off,off+e,e);
        int next=e==c && equal(off,off+e+b,e);
        base+=old; cand+=next;
        if(next && !old) improved++;
        if(old && !next) regressed++;
        off+=e+b+c;
    }
    if(off!=bytes) return 0;
    result[0]=rows; result[1]=base; result[2]=cand; result[3]=improved; result[4]=regressed;
    result[5]=(double)base/rows; result[6]=(double)cand/rows; result[7]=((double)cand-base)/rows;
    return 1;
}

static void sift(double *a, u32 root, u32 len) {
    for (;;) {
        u32 child=2*root+1;
        if(child>=len) return;
        if(child+1<len && a[child]<a[child+1]) child++;
        if(a[root]>=a[child]) return;
        double tmp=a[root]; a[root]=a[child]; a[child]=tmp; root=child;
    }
}
EXPORT("numeric_stats") int numeric_stats(u32 bytes, u32 n) {
    if(!n || n>MAX_ITEMS || bytes!=n*8) return 0;
    double *a=input.numbers, scale=0;
    for(u32 i=0;i<n;i++) {
        if(!__builtin_isfinite(a[i])) return 0;
        double abs=__builtin_fabs(a[i]);
        if(abs>scale) scale=abs;
    }
    double sum=0, correction=0;
    if(scale>0) for(u32 i=0;i<n;i++) {
        double v=a[i]/scale, updated=sum+v;
        correction+=__builtin_fabs(sum)>=__builtin_fabs(v) ? (sum-updated)+v : (v-updated)+sum;
        sum=updated;
    }
    for(u32 i=n/2;i>0;i--) sift(a,i-1,n);
    for(u32 len=n;len>1;) {
        len--; double tmp=a[0]; a[0]=a[len]; a[len]=tmp;
        sift(a,0,len);
    }
    double lower=a[(n-1)/2], upper=a[n/2];
    double median=(lower<0 && upper>0) ? (lower+upper)/2 : lower+(upper-lower)/2;
    result[0]=n; result[1]=a[0]; result[2]=((sum+correction)/n)*scale;
    result[3]=median; result[4]=a[(95*n+99)/100-1]; result[5]=a[n-1];
    return 1;
}
