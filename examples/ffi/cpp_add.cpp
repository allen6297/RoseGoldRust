extern "C" __declspec(dllexport) long long cpp_add(long long a, long long b) {
    return a + b + 3;
}

extern "C" __declspec(dllexport) void cpp_mark() {}
