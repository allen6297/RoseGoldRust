#ifndef RG_MOBILE_H
#define RG_MOBILE_H

/* iOS and Android share a "mobile" host: no desktop windows, no process spawn,
 * and no audio device until those backends exist. */

#if defined(__ANDROID__)
#define RG_MOBILE 1
#define RG_MOBILE_OS "android"
#elif defined(__APPLE__)
#include <TargetConditionals.h>
#if defined(TARGET_OS_IPHONE) && TARGET_OS_IPHONE
#define RG_MOBILE 1
#define RG_MOBILE_OS "ios"
#endif
#endif

#ifndef RG_MOBILE
#define RG_MOBILE 0
#endif

#endif
