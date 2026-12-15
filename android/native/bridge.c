#include <jni.h>
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>

extern uint32_t om_abi_version(void);
extern intptr_t om_render_v1(const uint8_t *, size_t, uint32_t, uint32_t, uint8_t *, size_t);

JNIEXPORT jbyteArray JNICALL Java_it_cryopg_omwebview_NativeBridge_render(
    JNIEnv *env, jobject self, jbyteArray source, jint width, jint profile) {
    (void)self;
    if (!source || width < 64 || width > 4096 || profile < 0 || profile > 5 || om_abi_version() != 1)
        return NULL;
    jsize n = (*env)->GetArrayLength(env, source);
    if (n < 0 || n > 16384) return NULL;
    uint8_t *input = malloc(n ? (size_t)n : 1);
    uint8_t *output = malloc(262144);
    jbyteArray result = NULL;
    if (!input || !output) goto done;
    (*env)->GetByteArrayRegion(env, source, 0, n, (jbyte*)input);
    if ((*env)->ExceptionCheck(env)) goto done;
    intptr_t len = om_render_v1(input, (size_t)n, (uint32_t)width, (uint32_t)profile, output, 262144);
    if (len < 0 || len > 262144) goto done;
    result = (*env)->NewByteArray(env, (jsize)len);
    if (result) (*env)->SetByteArrayRegion(env, result, 0, (jsize)len, (jbyte*)output);
done:
    free(input); free(output);
    return result;
}
