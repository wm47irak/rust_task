# Font Setup for Unicode Support

This application supports Bengali, Arabic, Hindi, Chinese, Japanese, Korean, Thai, and other world languages through the Noto Sans font family.

## Required Fonts

Download the following fonts from [Google Noto Fonts](https://fonts.google.com/noto) and place them in the `assets/fonts/` directory:

### Bengali
- **NotoSansBengali-Regular.ttf**
- Download: https://fonts.google.com/noto/specimen/Noto+Sans+Bengali

### Hindi/Devanagari
- **NotoSansDevanagari-Regular.ttf**
- Download: https://fonts.google.com/noto/specimen/Noto+Sans+Devanagari

### Arabic
- **NotoSansArabic-Regular.ttf**
- Download: https://fonts.google.com/noto/specimen/Noto+Sans+Arabic

### Chinese/Japanese/Korean (CJK)
- **NotoSansCJKsc-Regular.otf** (Simplified Chinese, also covers Japanese/Korean)
- Download: https://fonts.google.com/noto/specimen/Noto+Sans+SC
- Note: This is a large file (~16MB)

### Thai
- **NotoSansThai-Regular.ttf**
- Download: https://fonts.google.com/noto/specimen/Noto+Sans+Thai

### General Latin Fallback
- **NotoSans-Regular.ttf**
- Download: https://fonts.google.com/noto/specimen/Noto+Sans

## Installation Steps

1. Create the `assets/fonts/` directory if it doesn't exist
2. Download each font file from the links above
3. Place all `.ttf` and `.otf` files in `assets/fonts/`
4. Rebuild the application: `cargo build --release`

## Windows System Fonts Fallback

The application will also try to use Windows system fonts as fallback:
- Bengali: Nirmala.ttc, Vrinda.ttf
- Hindi: mangal.ttf
- Arabic: arial.ttf
- CJK: msyh.ttc (Microsoft YaHei), simsun.ttc
- Thai: leelawad.ttf
- Latin: segoeui.ttf

## Verification

After adding fonts, run the application and check the debug.log file for messages like:
```
Loaded bengali font from: assets/fonts/NotoSansBengali-Regular.ttf
Loaded devanagari font from: assets/fonts/NotoSansDevanagari-Regular.ttf
...
Font fallback chain: ["bengali", "devanagari", "arabic", "cjk", "thai", "noto_sans", "nerdfonts"]
```

## License

All Noto fonts are licensed under the SIL Open Font License (OFL), which allows free use in both personal and commercial applications.
