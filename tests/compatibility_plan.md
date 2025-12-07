# Compatibility Testing Plan with System Utilities

## Objective
Test compatibility of our WinZip AES encryption implementation with system utilities:
- `unzip` (Info-ZIP)
- `7z` (7-Zip)
- `zip` (Info-ZIP)

## Test Scenarios

### Test 1: Create archive with our utility → open with system utility
**Without password:**
- Create ZIP archive with our library
- Extract with `unzip`
- Extract with `7z`
- Verify file contents

**With AES password:**
- Create ZIP archive with AES-256 encryption using our library
- Extract with `unzip` (may not support WinZip AES)
- Extract with `7z` (supports WinZip AES)
- Verify file contents

### Test 2: Create archive with system utility → open with our utility
**Without password:**
- Create ZIP archive with `zip`
- Create ZIP archive with `7z`
- Extract with our library
- Verify file contents

**With AES password:**
- Create ZIP archive with AES encryption using `7z` (zip/unzip don't support WinZip AES)
- Extract with our library using password
- Verify file contents

## Expected Results

### WinZip AES Support:
- ✅ Our library: full support for AES-128/192/256
- ✅ 7z: full support for WinZip AES
- ❌ unzip/zip: Do NOT support WinZip AES (only ZipCrypto)

### Test Data:
- Simple text file: "Hello, World!"
- Binary data (PNG header)
- Multiple files in archive
- Empty files
- Files with non-ASCII names

## Notes
- Info-ZIP (zip/unzip) does not support WinZip AES encryption, only legacy ZipCrypto
- 7-Zip supports WinZip AES but uses its own implementation
- Our implementation conforms to WinZip AES specification
