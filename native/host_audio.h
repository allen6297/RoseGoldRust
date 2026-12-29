/* Native audio engine used by the interpreter and the LLVM runtime.
 * Paths are resolved by the caller. This host only sees WAV bytes.
 */

#ifndef RG_HOST_AUDIO_H
#define RG_HOST_AUDIO_H

#include <stddef.h>
#include <stdint.h>

const char *rg_audio_backend(void);
int64_t rg_audio_load_bytes(const unsigned char *bytes, size_t n, char *err, size_t errn);
void rg_audio_unload(int64_t sound);
int64_t rg_audio_play(int64_t sound, char *err, size_t errn);
void rg_audio_stop(int64_t voice);
void rg_audio_stop_all(void);
void rg_audio_set_volume(double volume);
double rg_audio_volume(void);
void rg_audio_wait(int64_t voice);
int32_t rg_audio_playing(int64_t voice);
int64_t rg_audio_tone(double freq, int32_t duration_ms, const char *wave, char *err, size_t errn);
int32_t rg_audio_duration_ms(int64_t sound);
int32_t rg_audio_sample_rate(int64_t sound);
int32_t rg_audio_channels(int64_t sound);

#endif
