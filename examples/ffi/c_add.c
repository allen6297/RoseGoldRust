__declspec(dllexport) long long c_add(long long a, long long b) {
    return a + b + 2;
}

__declspec(dllexport) double c_half(double n) {
    return n / 2.0;
}
