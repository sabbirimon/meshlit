// SPDX-License-Identifier: Apache-2.0
#include <jni.h>
#include <stdint.h>

// Called only on the native UI thread. The platform engine owns audio routing.
static JavaVM *vm;
static jobject app, engine;
static JNIEnv *env(void) {
    JNIEnv *e = NULL;
    if (!vm || (*vm)->AttachCurrentThread(vm,&e,NULL)!=JNI_OK) return NULL;
    return e;
}
static int failed(JNIEnv *e) {
    if (!(*e)->ExceptionCheck(e)) return 0;
    (*e)->ExceptionClear(e);
    return 1;
}
void mesh_voice_init(JavaVM *jvm, jobject activity) {
    vm=jvm;
    JNIEnv *e=env();
    if(e) app=(*e)->NewGlobalRef(e,activity);
}
static int prepare(JNIEnv *e) {
    if(engine) return 1;
    jclass cls=(*e)->FindClass(e,"android/speech/tts/TextToSpeech");
    if(!cls || failed(e))return 0;
    jmethodID init=(*e)->GetMethodID(e,cls,"<init>","(Landroid/content/Context;Landroid/speech/tts/TextToSpeech$OnInitListener;)V");
    if(!init || failed(e))return 0;
    jobject tts=(*e)->NewObject(e,cls,init,app,NULL);
    if(failed(e)||!tts)return 0;
    engine=(*e)->NewGlobalRef(e,tts);
    return engine!=NULL;
}
int mesh_voice_play(const uint16_t *text,int len,float pitch,float rate) {
    JNIEnv *e=env();
    if(!e||!app||(*e)->PushLocalFrame(e,24)<0)return -1;
    int rc=-1;
    if(!prepare(e))goto done;
    jclass cls=(*e)->GetObjectClass(e,engine);
    jmethodID get=(*e)->GetMethodID(e,cls,"getVoice","()Landroid/speech/tts/Voice;");
    jobject voice=(*e)->CallObjectMethod(e,engine,get);
    if(failed(e)||!voice){rc=1;goto done;}
    jclass vc=(*e)->GetObjectClass(e,voice);
    jmethodID net=(*e)->GetMethodID(e,vc,"isNetworkConnectionRequired","()Z");
    if((*e)->CallBooleanMethod(e,voice,net)||failed(e))goto done;
    jmethodID p=(*e)->GetMethodID(e,cls,"setPitch","(F)I");
    jmethodID r=(*e)->GetMethodID(e,cls,"setSpeechRate","(F)I");
    (*e)->CallIntMethod(e,engine,p,pitch);(*e)->CallIntMethod(e,engine,r,rate);
    if(failed(e))goto done;
    jmethodID speak=(*e)->GetMethodID(e,cls,"speak","(Ljava/lang/CharSequence;ILandroid/os/Bundle;Ljava/lang/String;)I");
    jstring words=(*e)->NewString(e,text,len), id=(*e)->NewStringUTF(e,"meshlit-companion");
    rc=(*e)->CallIntMethod(e,engine,speak,words,0,NULL,id);
done:
    if(failed(e))rc=-1;
    (*e)->PopLocalFrame(e,NULL);
    return rc;
}
void mesh_voice_stop(int shutdown) {
    JNIEnv *e=env();
    if(!e)return;
    if(engine) {
        jclass cls=(*e)->GetObjectClass(e,engine);
        jmethodID stop=(*e)->GetMethodID(e,cls,"stop","()I");
        (*e)->CallIntMethod(e,engine,stop);
        if(shutdown){
            jmethodID close=(*e)->GetMethodID(e,cls,"shutdown","()V");
            (*e)->CallVoidMethod(e,engine,close);
            (*e)->DeleteGlobalRef(e,engine);engine=NULL;
        }
        failed(e);(*e)->DeleteLocalRef(e,cls);
    }
    if(shutdown && app){(*e)->DeleteGlobalRef(e,app);app=NULL;}
}
