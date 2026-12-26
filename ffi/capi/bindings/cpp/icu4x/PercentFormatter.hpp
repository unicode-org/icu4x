#ifndef ICU4X_PercentFormatter_HPP
#define ICU4X_PercentFormatter_HPP

#include "PercentFormatter.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "DataError.hpp"
#include "DataProvider.hpp"
#include "Decimal.hpp"
#include "Locale.hpp"
#include "Parts.hpp"
#include "PercentFormatterOptionsV1.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_PercentFormatter_create_v1_mv1_result {union {icu4x::capi::PercentFormatter* ok; icu4x::capi::DataError err;}; bool is_ok;} icu4x_PercentFormatter_create_v1_mv1_result;
    icu4x_PercentFormatter_create_v1_mv1_result icu4x_PercentFormatter_create_v1_mv1(const icu4x::capi::Locale* locale, icu4x::capi::PercentFormatterOptionsV1 options);

    typedef struct icu4x_PercentFormatter_create_v1_with_provider_mv1_result {union {icu4x::capi::PercentFormatter* ok; icu4x::capi::DataError err;}; bool is_ok;} icu4x_PercentFormatter_create_v1_with_provider_mv1_result;
    icu4x_PercentFormatter_create_v1_with_provider_mv1_result icu4x_PercentFormatter_create_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::PercentFormatterOptionsV1 options);

    void icu4x_PercentFormatter_format_mv1(const icu4x::capi::PercentFormatter* self, const icu4x::capi::Decimal* value, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_PercentFormatter_format_to_parts_mv1(const icu4x::capi::PercentFormatter* self, const icu4x::capi::Decimal* value, icu4x::capi::Parts* parts, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_PercentFormatter_format_to_parts_utf16_mv1(const icu4x::capi::PercentFormatter* self, const icu4x::capi::Decimal* value, icu4x::capi::Parts* parts, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_PercentFormatter_destroy_mv1(PercentFormatter* self);

    } // extern "C"
} // namespace capi
} // namespace

inline icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError> icu4x::PercentFormatter::create_v1(const icu4x::Locale& locale, icu4x::PercentFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_PercentFormatter_create_v1_mv1(locale.AsFFI(),
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::PercentFormatter>>(std::unique_ptr<icu4x::PercentFormatter>(icu4x::PercentFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError> icu4x::PercentFormatter::create_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::PercentFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_PercentFormatter_create_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::PercentFormatter>>(std::unique_ptr<icu4x::PercentFormatter>(icu4x::PercentFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::string icu4x::PercentFormatter::format(const icu4x::Decimal& value) const {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    icu4x::capi::icu4x_PercentFormatter_format_mv1(this->AsFFI(),
        value.AsFFI(),
        &write);
    return output;
}
template<typename W>
inline void icu4x::PercentFormatter::format_write(const icu4x::Decimal& value, W& writeable) const {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    icu4x::capi::icu4x_PercentFormatter_format_mv1(this->AsFFI(),
        value.AsFFI(),
        &write);
}

inline std::string icu4x::PercentFormatter::format_to_parts(const icu4x::Decimal& value, icu4x::Parts& parts) const {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    icu4x::capi::icu4x_PercentFormatter_format_to_parts_mv1(this->AsFFI(),
        value.AsFFI(),
        parts.AsFFI(),
        &write);
    return output;
}
template<typename W>
inline void icu4x::PercentFormatter::format_to_parts_write(const icu4x::Decimal& value, icu4x::Parts& parts, W& writeable) const {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    icu4x::capi::icu4x_PercentFormatter_format_to_parts_mv1(this->AsFFI(),
        value.AsFFI(),
        parts.AsFFI(),
        &write);
}

inline std::u16string icu4x::PercentFormatter::format_to_parts16(const icu4x::Decimal& value, icu4x::Parts& parts) const {
    std::u16string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString16(output);
    icu4x::capi::icu4x_PercentFormatter_format_to_parts_utf16_mv1(this->AsFFI(),
        value.AsFFI(),
        parts.AsFFI(),
        &write);
    return output;
}
template<typename W>
inline void icu4x::PercentFormatter::format_to_parts16_write(const icu4x::Decimal& value, icu4x::Parts& parts, W& writeable) const {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    icu4x::capi::icu4x_PercentFormatter_format_to_parts_utf16_mv1(this->AsFFI(),
        value.AsFFI(),
        parts.AsFFI(),
        &write);
}

inline const icu4x::capi::PercentFormatter* icu4x::PercentFormatter::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::PercentFormatter*>(this);
}

inline icu4x::capi::PercentFormatter* icu4x::PercentFormatter::AsFFI() {
    return reinterpret_cast<icu4x::capi::PercentFormatter*>(this);
}

inline const icu4x::PercentFormatter* icu4x::PercentFormatter::FromFFI(const icu4x::capi::PercentFormatter* ptr) {
    return reinterpret_cast<const icu4x::PercentFormatter*>(ptr);
}

inline icu4x::PercentFormatter* icu4x::PercentFormatter::FromFFI(icu4x::capi::PercentFormatter* ptr) {
    return reinterpret_cast<icu4x::PercentFormatter*>(ptr);
}

inline void icu4x::PercentFormatter::operator delete(void* ptr) {
    icu4x::capi::icu4x_PercentFormatter_destroy_mv1(reinterpret_cast<icu4x::capi::PercentFormatter*>(ptr));
}


#endif // ICU4X_PercentFormatter_HPP
