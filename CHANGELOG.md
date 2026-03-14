# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-03-14

### Added

- **AWS China Regions Support**: Full support for AWS China regions (cn-north-1, cn-northwest-1) with CNY pricing
  - New `new_china()` constructor for creating China region clients
  - New `is_china_region()` public method to check if a region is a China region
  - China pricing endpoint: `api.pricing.cn-northwest-1.amazonaws.com.cn`
  - CNY currency support in price extraction
  - Currency-aware display formatting (¥ for China, $ for global)
  - Region mapping: cn-north-1 → "China (Beijing)", cn-northwest-1 → "China (Ningxia)"

### Changed

- Updated README with China regions documentation
- Updated lib.rs documentation with China support details

## [0.1.0] - 2026-03-07

### Added

- Initial release
- Storage pricing (per GB-month) for all S3 storage classes
- Request pricing for Class A (PUT, COPY, POST, LIST) and Class B (GET, SELECT)
- Data transfer pricing (to internet and cross-region)
- Two-tier caching system (positive + negative cache)
- Static filter caching with OnceLock
- Comprehensive test suite
- Documentation (README, lib docs)

### Features

- **Storage Classes**: STANDARD, STANDARD_IA, ONEZONE_IA, INTELLIGENT_TIERING, GLACIER, GLACIER_FLEXIBLE_RETRIEVAL, DEEP_ARCHIVE, GLACIER_IR, GLACIER_INSTANT_RETRIEVAL, EXPRESS_ONEZONE, REDUCED_REDUNDANCY
- **Regions**: All standard AWS global regions
- **Pricing API**: Uses us-east-1 endpoint (api.pricing.us-east-1.amazonaws.com)

### Performance Optimizations

- Negative caching: ~30-50% fewer API calls
- Static filter caching: ~10-15% fewer allocations
- Early return extraction: ~50% faster price extraction
- Efficient JSON filtering: ~20-30% faster lookups