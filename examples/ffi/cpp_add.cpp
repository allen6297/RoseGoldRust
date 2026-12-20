#if defined(_WIN32)
#define RG_EXPORT __declspec(dllexport)
#else
#define RG_EXPORT
#endif

extern "C" RG_EXPORT long long cpp_add(long long a, long long b) {
    return a + b + 3;
}

extern "C" RG_EXPORT void cpp_mark() {}
