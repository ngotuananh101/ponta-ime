// Development-only ABI shim; never linked into the product.
#include <cstddef>
#include <cstdint>

#ifndef PONTA_TARGET
#error "Specify the PontaIME harness target"
#endif

extern "C" void ponta_fuzz(const std::uint8_t*, std::size_t, std::uint32_t);

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* data, std::size_t size) {
    ponta_fuzz(data, size, PONTA_TARGET);
    return 0;
}
