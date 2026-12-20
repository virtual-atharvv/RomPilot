# RomPilot उपयोगकर्ता गाइड (हिन्दी)

> [!IMPORTANT]
> **प्री-अल्फ़ा सूचना (`0` वास्तविक फ़्लैश किए गए):** डिफ़ॉल्ट और `Nightly` डेस्कटॉप बिल्ड में सभी डिवाइस-लेखन (write), बूटलोडर अनलॉक और फ़्लैश कमांड **पूरी तरह बंद रहते हैं (`real_flash_enabled: false` — "Writes Disabled (Nightly Safe)" / "फ़्लैशिंग बंद है (Nightly सुरक्षित)")**। आप अपने फ़ोन में कोई बदलाव किए बिना सुरक्षित रूप से रीड-ऑनली स्काउट जांच (Scout Scan), Google `platform-tools` सेटअप, आधिकारिक ROM स्रोत खोज और स्थानीय फ़ाइल जाँच (**Drop & Check**) का उपयोग कर सकते हैं। उत्पादन (production) रजिस्ट्री साइनिंग कुंजियाँ भी अभी खाली हैं, इसलिए स्वामी द्वारा ऑफ़लाइन कुंजी समारोह (key ceremony) पूरा करने तक रजिस्ट्री जाँच सुरक्षित रूप से `UnknownDevice` पर रुक जाती है।

यह गाइड आपको RomPilot डाउनलोड करने से लेकर डिवाइस स्कैन, **Drop & Check** भरोसा स्तर (`L3`/`L2`/`L1`/`L0`) और संगतता निर्णय (verdict) पढ़ने, समस्या निवारण करने और अपना डेटा सुरक्षित रखने की पूरी प्रक्रिया बताती है।

---

## 1. RomPilot डाउनलोड करें और `SHA256SUMS` सत्यापित करें

1. केवल आधिकारिक GitHub रिलीज़ पृष्ठ से अपने कंप्यूटर के लिए इंस्टॉलर डाउनलोड करें:
   - टैग की गई रिलीज़: <https://github.com/virtual-atharvv/RomPilot/releases>
   - स्वचालित `Nightly` प्री-रिलीज़ (फ़्लैशिंग बंद): <https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly>
   - उसी रिलीज़ पृष्ठ से `SHA256SUMS` फ़ाइल भी डाउनलोड करें।
2. **इंस्टॉलर चलाने से पहले `SHA-256` चेकसम अवश्य जाँचें:**
   - **Linux:**
     ```bash
     sha256sum -c SHA256SUMS --ignore-missing
     ```
   - **macOS:**
     ```bash
     shasum -a 256 -c SHA256SUMS --ignore-missing
     ```
   - **Windows (PowerShell):**
     ```powershell
     Get-FileHash .\RomPilot-nightly-windows-setup.exe -Algorithm SHA256
     ```
     दिखाए गए 64-अक्षरों के हेक्स हैश की **अक्षर-दर-अक्षर** तुलना `SHA256SUMS` फ़ाइल में मौजूद सही फ़ाइल नाम से करें (यदि हैश मेल न खाए, तो फ़ाइल हटा दें और दोबारा डाउनलोड करें)।
3. **अतिरिक्त सत्यापन (GitHub Build Provenance व रिलीज़ हस्ताक्षर):**
   ```bash
   gh attestation verify <downloaded-installer-filename> --owner virtual-atharvv
   ```
   यदि किसी टैग की गई रिलीज़ पर `SHA256SUMS.sig` और `ROMPILOT-RELEASE-PUBKEY.pem` उपलब्ध हों:
   ```bash
   openssl pkeyutl -verify -pubin -inkey ROMPILOT-RELEASE-PUBKEY.pem \
     -rawin -in SHA256SUMS -sigfile SHA256SUMS.sig
   ```
4. **Windows SmartScreen / macOS Gatekeeper चेतावनी के बारे में:**
   - बिना डिजिटल हस्ताक्षर वाले `Nightly` और प्री-रिलीज़ बिल्ड Windows SmartScreen (*"Windows protected your PC"*, *Unknown publisher*) या macOS Gatekeeper चेतावनी दिखाते हैं। नए कोड-साइनिंग प्रमाणपत्र के साथ भी प्रतिष्ठा (reputation) बनने तक Windows पर SmartScreen चेतावनी दिख सकती है। SmartScreen चेतावनी पार करने से **पहले** अपना `SHA256SUMS` हैश और GitHub attestation मेल खाना सुनिश्चित करें।
   - प्रत्येक OS के लिए चरण-दर-चरण निर्देश (और क्या *बंद न करें*) [`install-notes-unsigned.md`](install-notes-unsigned.md) में हैं।

---

## 2. पहला चरण: `platform-tools` लाइसेंस स्वीकार करें और डाउनलोड करें

Google की Android SDK शर्तों (§3.4) के अनुसार तृतीय-पक्ष ऐप अपने इंस्टॉलर में `adb` और `fastboot` को सीधे बंडल नहीं कर सकते। इसलिए RomPilot पहली बार चलाने पर इन्हें सुरक्षित रूप से सीधे Google से डाउनलोड करता है:

1. RomPilot खोलें और **1. कनेक्ट और स्कैन (1. Connect & Scan)** टैब पर जाएँ।
2. सबसे ऊपर **Google Android SDK Platform-Tools (r37.0.3)** बैनर में:
   - Google की Android SDK लाइसेंस शर्तें (<https://developer.android.com/studio/terms>) पढ़ें।
   - लाइसेंस स्वीकार करने वाले चेकबॉक्स पर टिक लगाएँ।
   - **Google Platform-Tools (r37.0.3) डाउनलोड व सत्यापित करें (Download & Verify Google Platform-Tools (r37.0.3))** बटन दबाएँ।
3. RomPilot सीधे `dl.google.com` से HTTPS पर `r37.0.3` ज़िप डाउनलोड करता है, अनपैक करने से पहले सटीक फ़ाइल आकार व `SHA-256` जाँचता है, सिमलिंक और पाथ-ट्रेवर्सल रोकता है, और `adb` व `fastboot` को अपने निजी ऐप डेटा फ़ोल्डर में सुरक्षित रखता है। यह आपके वर्तमान वर्किंग फ़ोल्डर से किसी भी पहले से मौजूद `adb` बाइनरी को कभी नहीं चलाता।
4. प्रक्रिया पूरी होते ही ऊपर स्टेटस बैज **Platform-Tools (37.0.3): Installed & Verified** दिखने लगेगा और हर 2 सेकंड में डिवाइस खोज शुरू हो जाएगी।

---

## 3. अपना फ़ोन जोड़ें (USB केबल या Wi-Fi)

अपने फ़ोन के अनुसार नीचे दिया गया विकल्प चुनें। **यदि आपके पास USB डेटा केबल है तो Wi-Fi की ज़रूरत नहीं है; और बूटलोडर (`fastboot`) से जुड़े कामों के लिए USB केबल हमेशा अनिवार्य होता है।**

### विकल्प A: USB केबल से जोड़ें (`< Android 11` और Android 11+ सभी के लिए)

1. अपने फ़ोन में **Settings -> About phone** खोलें और **Build number** पर 7 बार टैप करके Developer options चालू करें।
2. **Settings -> System -> Developer options** (कुछ ब्रांड में *Additional settings -> Developer options*) खोलें और **USB debugging** चालू करें।
3. फ़ोन को **USB डेटा केबल** से सीधे कंप्यूटर के USB पोर्ट में लगाएँ (बिना पावर वाले USB हब और केवल-चार्जिंग केबल का उपयोग न करें)।
4. फ़ोन की स्क्रीन अनलॉक करें। **"Allow USB debugging?"** संवाद दिखने पर **Allow** टैप करें।
5. यदि फ़ोन एक साथ USB और Wi-Fi दोनों से जुड़ा हो, तो RomPilot दोनों प्रविष्टियों को अपने-आप जोड़कर **USB केबल** को प्राथमिकता देता है।

### विकल्प B: Wi-Fi से जोड़ें (केवल `Android 11+` फ़ोन के लिए)

> वायरलेस डिबगिंग केवल बूट किए गए Android के भीतर चलती है और पूर्णतः **रीड-ऑनली स्कैन** के लिए ही है। बूटलोडर अनलॉक और फ़्लैशिंग हमेशा Android से बाहर **USB केबल** के माध्यम से ही होते हैं।

1. फ़ोन और कंप्यूटर को एक ही Wi-Fi नेटवर्क से जोड़ें (जहाँ AP/client isolation बंद हो)।
2. `Android 11+` फ़ोन पर **Developer options -> Wireless debugging** चालू करें।
3. RomPilot में **विकल्प 2: Wi-Fi से जोड़ें (Android 11+ QR और पेयरिंग कोड)** के अंतर्गत दोनों में से कोई एक तरीका अपनाएँ:
   - **QR कोड से पेयर करें:** RomPilot में **Generate Pairing QR** दबाएँ, फ़ोन पर **Pair device with QR code** चुनकर QR स्कैन करें, फिर **Find & Pair QR Phone** दबाएँ।
   - **6-अंकीय कोड से पेयर करें:** फ़ोन पर **Pair device with pairing code** चुनें, वहाँ दिख रहा `IP:port` और 6-अंकीय कोड RomPilot में भरें (यदि mDNS स्वतः न जुड़े तो मुख्य Wireless debugging का `Connect IP:port` भी भरें), और **Pair with Code** दबाएँ।

### विकल्प C: बिना केबल / ऑफ़लाइन विकल्प

- **ऑन-डिवाइस Android Scout (`CanIFlash`):** फ़ोन पर `CanIFlash` (`apps/android-scout`) इंस्टॉल करें, **निजी जानकारी हटाकर रिपोर्ट साझा करें** या **रिपोर्ट कॉपी करें** चुनें, और परिणाम को RomPilot के **विकल्प 3: ऑन-डिवाइस Android Scout रिपोर्ट (CanIFlash / JSON) आयात करें** में पेस्ट/लोड करें।
- **कच्चा `getprop` डंप:** किसी भी कंप्यूटर से `adb shell getprop` का आउटपुट लेकर **विकल्प 4: कच्चा adb shell getprop डंप पेस्ट करें** में डालें। RomPilot केवल अनुमत प्रॉपर्टी पढ़ता है और सीरियल नंबर, IMEI, MAC व बिल्ड ID स्वतः हटा देता है।

> [!TIP]
> **सत्र सुरक्षा:** स्कैन पूरा होने के बाद फ़ोन की **Developer options** में जाकर **USB debugging** और **Wireless debugging** बंद कर दें।

---

## 4. रीड-ऑनली स्काउट स्कैन चलाएँ

1. **1. कनेक्ट और स्कैन** में हर 2 सेकंड चलने वाली लाइव डिवाइस सूची देखें। जब आपके फ़ोन के आगे **Device** स्थिति दिखे, तो उसे चुनें।
2. **Scan Selected Device** दबाएँ।
   - RomPilot केवल आपके चुने हुए डिवाइस पर `-s` के साथ रीड-ऑनली `getprop` व बैटरी जांच चलाता है। यह न कभी `adb tcpip` चालू करता है, न कोई छुपा ड्राइवर इंस्टॉल करता है, और **शून्य (0)** राइट कमांड चलाता है।
3. **वैकल्पिक फ़ास्टबूट जांच:** यदि फ़ोन USB से बूटलोडर (`fastboot`) मोड में जुड़ा है, तो **Inspect USB Bootloader (Read-Only)** दबाकर `product` कोडनेम, अनलॉक स्थिति, सक्रिय स्लॉट (`a`/`b`) और एंटी-रोलबैक इंडेक्स (`S2`, `S6`) देखें।
4. **गोपनीयता-शोधित स्काउट रिपोर्ट (Redacted Scout Report)** देखें:
   - `Read-Only Verified: Yes`, **Codename**, **Model**, **SKU**, **Android / Security Patch**, **Bootloader Unlocked**, और **Battery / A/B Slots** की जाँच करें।
   - किसी फ़ोरम या GitHub Issue में मदद माँगने के लिए **शोधित रिपोर्ट साझा करें (Share Redacted Report)** दबाएँ — इससे सीरियल नंबर, IMEI, MAC पता, LAN IP और कंप्यूटर के होम-फ़ोल्डर पाथ अपने-आप हट जाते हैं।

---

## 5. आधिकारिक ROM खोजें और Drop & Check (`L3` / `L2` / `L1` / `L0`) से फ़ाइल जाँचें

### आधिकारिक ROM स्रोत देखें (**2. ROM स्रोत / 2. ROM Sources**)

1. **2. ROM स्रोत** टैब खोलें। स्कैन किया गया कोडनेम स्वतः भर जाएगा।
2. **आधिकारिक ROM स्रोत खोजें** दबाएँ ताकि LineageOS, crDroid, `/e/OS` और Pixel (GrapheneOS / CalyxOS) के आधिकारिक HTTPS लिंक दिख सकें। यदि कोई फ़ीड उपलब्ध न हो, तो वह स्पष्ट रूप से `Unavailable` दिखता है ("कोई ROM नहीं" का झूठा दावा नहीं करता)।
3. **Telegram बिल्ड के लिए:**
   - **पथ A:** अपने Telegram ऐप से डाउनलोड की गई फ़ाइल को सीधे **3. फ़ाइल जाँच (Drop & Check)** में डालें। RomPilot कभी Telegram चैनल स्क्रैप (`t.me/s/`) नहीं करता।
   - **पथ B:** यदि अनुरक्षक (maintainer) ने हस्ताक्षरित `rompilot.json` दिया है, तो उसे पिन की गई पब्लिशर कुंजी से सत्यापित करें। सत्यापित होने पर भी ऐप **`Signed by <publisher> — NOT vouched safe` (`सुरक्षित होने की गारंटी नहीं`)** बैज दिखाता है (पब्लिशर हस्ताक्षर केवल मूल स्रोत प्रमाणित करता है, डिवाइस सुरक्षा नहीं)।

### स्थानीय ROM, फ़ास्टबूट ज़िप, रिकवरी या `.img` जाँचें (**3. Drop & Check**)

1. **3. फ़ाइल जाँच (Drop & Check)** टैब खोलें। स्कैन के बाद **स्कैन किया गया फ़ोन (Scanned Phone Target)** चुनें, या बिना फ़ोन जोड़े केवल नाम से जाँचने के लिए **ऑफ़लाइन लक्ष्य (Offline Target)** चुनकर कोडनेम भरें।
2. अपनी `.zip` या `.img` फ़ाइल विंडो में खींचकर छोड़ें या पाथ दर्ज करें।
   - वैकल्पिक (`L2` सत्यापन के लिए): **आधिकारिक HTTPS स्रोत URL** और **आधिकारिक SHA-256 हैश** (64 हेक्स अक्षर) भरें।
   - वैकल्पिक **सह-फ़ाइल / Add-On व रिकवरी सेट जांच**: यदि आप ROM के साथ GApps, फ़र्मवेयर, कर्नेल या रिकवरी `.img`/`.zip` भी जाँचना चाहते हैं, तो इसे खोलकर सह-फ़ाइल जोड़ें। पूरा सेट एक साथ संगत होना चाहिए (`Whole Set Coherent`)।
3. **निजी कॉपी बनाकर फ़ाइल जाँचें (रीड-ऑनली)** दबाएँ। RomPilot फ़ाइल की एक निजी `0700` रीड-ऑनली कॉपी बनाता है, सिंगल-पास `SHA-256` निकालता है, ज़िप-बम / पाथ-ट्रेवर्सल / सिमलिंक से सुरक्षा जाँचता है, और इन चार स्तरों में से एक देता है:

| भरोसा स्तर (Trust Tier) | अर्थ | फ़्लैशिंग पात्रता |
|---|---|---|
| **`L3 Verified`** | हस्ताक्षरित RomPilot रजिस्ट्री या पिन किए गए प्रोजेक्ट हस्ताक्षर से मेल खाती है | **गाइडेड लेन अनुमत** (उत्पादन कुंजियाँ व हार्डवेयर गेट पूरे होने पर) |
| **`L2 Source-matched`** | फ़ाइल का वास्तविक `SHA-256` आधिकारिक HTTPS स्रोत हैश से सटीक मेल खाता है | **गाइडेड लेन अनुमत** (आधिकारिक स्रोत दिखाते हुए) |
| **`L1 Fits, unknown origin`** | मेटाडेटा फ़ोन से मेल खाता है, पर कोई सत्यापित हस्ताक्षर या आधिकारिक हैश बाइट्स की पुष्टि नहीं करता (जैसे समुदाय/Telegram बिल्ड या बदली गई ज़िप) | **केवल एक्सपर्ट लेन (Expert Lane Only)** — गाइडेड इंस्टॉल में अवरुद्ध; पूर्ण-पहुँच गोपनीयता चेतावनी लागू |
| **`L0 Refused`** | गलत कोडनेम/मॉडल, असंगत सह-फ़ाइल/रिकवरी, बिना L2/L3 हैश की `.img` फ़ाइल, ज़िप-बम, पाथ-ट्रेवर्सल, सिमलिंक या अपठनीय आर्काइव | **कभी अनुमत नहीं — कोई छूट नहीं** |

> [!WARNING]
> **फ़ाइल जांच की स्पष्ट सीमा:** फ़ाइल जांच केवल यह दिखाती है कि फ़ाइल आपके फ़ोन के लिए होने का *दावा* करती है और प्रकाशित हैश से मेल खाती है। यह प्रमाणित नहीं कर सकती कि कोई अनजान ROM मैलवेयर-मुक्त है।

---

## 6. अपना संगतता निर्णय (Verdict) पढ़ें (**4. भरोसा व सत्यापन / 4. Trust & Verify**)

**4. भरोसा व सत्यापन** टैब खोलकर अपने डिवाइस का कुल निर्णय और स्थानीय सत्यापन उपकरण देखें:

| निर्णय (Verdict) | अर्थ | अगला कदम |
|---|---|---|
| **`Supported`** | रखरखाव वाला, हस्ताक्षरित रजिस्ट्री नुस्खा (recipe) मौजूद है और फ़ोन पूर्व-शर्तें पूरी करता है | विवरण देखें (उत्पादन कुंजियाँ व हार्डवेयर अटेस्टेशन पूरे होने पर सक्रिय) |
| **`NeedsPrerequisite`** | अनलॉक/फ़्लैशिंग केवल एक आवश्यक चरण के बाद संभव है (OEM अनलॉक, निर्माता स्वीकृति प्रतीक्षा अवधि, फ़र्मवेयर अपडेट, या बैटरी चार्ज >= 60%) | सूचीबद्ध पूर्व-शर्त चरण पहले पूरे करें |
| **`UnlockBlocked`** | फ़ोन निर्माता या कैरियर वेरिएंट बूटलोडर अनलॉक रोकता है (जैसे Samsung One UI 8+, Huawei/Honor/vivo/ASUS, या कैरियर-लॉक मॉडल) | **रुक जाएँ।** कोई एक्स्प्लॉइट या ज़बरदस्ती फ़्लैश का प्रयास न करें |
| **`NoVerifiedRom`** | बूटलोडर अनलॉक हो सकता है, लेकिन रजिस्ट्री का कोई भी सत्यापित ROM RomPilot की सुरक्षा कसौटी पूरी नहीं करता | **रुक जाएँ** (या डिफ़ॉल्ट बिल्ड में बिना फ़्लैश किए केवल Drop & Check से ऑफ़लाइन जाँच करें) |
| **`UnknownDevice`** | RomPilot फ़ोन की पहचान निश्चित रूप से नहीं कर सका, या उत्पादन की पिन की गई कुंजियाँ अभी प्रावधानित नहीं हैं | **रुक जाएँ।** फ़ोन पर कुछ नहीं लिखा जाएगा |

इसी टैब में आप **Verify Local ROM / Stock Restore SHA-256** चला सकते हैं और **सार्वजनिक कोडनेम तैयारी पृष्ठ (`.md`)** भी निर्यात कर सकते हैं।

---

## 7. समस्या निवारण (USB, Wi-Fi और ड्राइवर)

### केवल-चार्जिंग बनाम डेटा USB केबल
- **लक्षण:** फ़ोन चार्ज तो होता है, पर स्क्रीन पर *Allow USB debugging?* नहीं आता और `adb devices` खाली रहता है।
- **समाधान:** कई बंडल केबल या केवल-चार्जिंग केबल में केवल पावर तार (`5V` / `GND`) होते हैं और डेटा तार (`D+` / `D-`) नहीं होते। किसी सत्यापित **USB डेटा केबल** (या OEM डेटा केबल) का उपयोग करें, USB-C हब/फ़्रंट-पैनल एक्सटेंशन पोर्ट से बचें, और केबल सीधे PC के पीछे/मुख्य USB पोर्ट में लगाएँ। फ़ोन की नोटिफ़िकेशन शेड जाँचें और सुनिश्चित करें कि USB मोड किसी USB-प्रतिबंधित मोड से ब्लॉक न हो।

### Linux USB अनुमति (`no permissions` / `udev` व `plugdev`)
- **लक्षण:** RomPilot में **Linux USB permission required (`no permissions`)** दिखता है।
- **समाधान:** अपने वितरण के अनुसार Android `udev` नियम इंस्टॉल करें, अपने सामान्य उपयोगकर्ता को डिवाइस एक्सेस दें, और ADB सर्वर रीस्टार्ट करें। `adb` को सामान्य उपयोगकर्ता के रूप में चलाएँ — कभी `sudo` या root के रूप में नहीं।
- **Debian / Ubuntu** (`android-sdk-platform-tools-common`, समूह `plugdev`):
  ```bash
  sudo apt install -y android-sdk-platform-tools-common
  sudo usermod -aG plugdev "$USER"
  # Log out and log back in for the new group membership to apply, then run:
  adb kill-server && adb devices
  ```
- **Fedora 42+** (`android-tools`; Android `udev` नियम `systemd-udev` में `uaccess` ACL के साथ आते हैं, इसलिए `plugdev` या `adbusers` समूह की ज़रूरत नहीं — स्थानीय डेस्कटॉप सत्र में लॉग-इन रहें):
  ```bash
  sudo dnf install -y android-tools systemd-udev
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **Arch Linux** (`android-tools` + `android-udev`, समूह `adbusers`):
  ```bash
  sudo pacman -S --needed android-tools android-udev
  sudo usermod -aG adbusers "$USER"
  # Log out and log back in for the new group membership to apply, then run:
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **openSUSE (Tumbleweed / Leap 16+)** (`android-tools` + `android-udev-rules`, समूह `adbusers`):
  ```bash
  sudo zypper install -y android-tools android-udev-rules
  sudo usermod -aG adbusers "$USER"
  # Log out and log back in for the new group membership to apply, then run:
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **फिर भी `no permissions` दिखे?** नियम रीलोड करने के बाद फ़ोन दोबारा जोड़ें और **Allow USB debugging** संकेत स्वीकार करें। `id` से अपनी समूह सदस्यता जाँचें (Debian/Ubuntu पर `plugdev`, Arch/openSUSE पर `adbusers`; Fedora अतिरिक्त समूह के बिना `uaccess` का उपयोग करता है)।

### Windows OEM USB और फ़ास्टबूट ड्राइवर
- **लक्षण:** Windows पर `ADB Devices` या **Inspect USB Bootloader (Read-Only)** में फ़ोन नहीं दिखता।
- **कारण:** RomPilot कभी भी USB/कर्नेल ड्राइवर बंडल, डाउनलोड या चुपचाप इंस्टॉल नहीं करता, और Windows driver signature enforcement बंद करने के लिए नहीं कहता। केवल फ़ोन निर्माता की **आधिकारिक ड्राइवर** इंस्टॉल करें; तीसरी-पार्टी द्वारा repackaged ड्राइवर पैक या "all-in-one" ड्राइवर साइटों का उपयोग न करें।
- **समाधान — Device Manager में दोनों USB स्थितियाँ जाँचें:**
  1. सत्यापित USB डेटा केबल से फ़ोन जोड़ें। **Device Manager** खोलें (**Start** बटन पर right-click → **Device Manager**, या `Win+X` → **Device Manager**) और **Android Device**, **Portable Devices** तथा **Other devices** फैलाएँ।
  2. **ADB स्थिति (फ़ोन Android में बूट, Developer options → USB debugging चालू और authorised):** स्वस्थ कनेक्शन पर पीला चेतावनी त्रिकोण नहीं होता और आमतौर पर **Android Composite ADB Interface** या **Android ADB Interface** दिखता है। उस पर right-click → **Properties** और पुष्टि करें कि डिवाइस स्थिति ठीक से काम कर रही है। यदि इसके बजाय **Other devices** में सामान्य **Android** डिवाइस पीले त्रिकोण के साथ दिखे — या `ADB Devices` फिर भी खाली हो — तो नीचे दिया आधिकारिक ड्राइवर इंस्टॉल करें। यदि `adb devices` में `unauthorized` दिखे, तो अगला अनुभाग देखें।
  3. **Bootloader / Fastboot स्थिति (फ़ोन Fastboot/bootloader मोड में बूट और USB से जुड़ा):** स्वस्थ कनेक्शन आमतौर पर बिना चेतावनी त्रिकोण के **Android Bootloader Interface** दिखाता है। यदि **Inspect USB Bootloader (Read-Only)** फिर भी फ़ोन नहीं पहचानता, तो **Other devices** में पीले त्रिकोण वाला अज्ञात/Android डिवाइस जाँचें और आधिकारिक ड्राइवर इंस्टॉल करें। दोनों स्थितियाँ जाँचें क्योंकि Windows ADB और Fastboot के लिए अलग ड्राइवर इस्तेमाल कर सकता है।
  4. डाउनलोड किया ड्राइवर इंस्टॉल करने के लिए चिह्नित डिवाइस पर right-click → **Update driver** → **Browse my computer for drivers** और एक्सट्रैक्ट किया हुआ आधिकारिक ड्राइवर फ़ोल्डर चुनें (या निर्माता के निर्देशानुसार उसका installer चलाएँ)। फ़ोन जोड़ने के बाद **Windows Update → View optional updates → Driver updates** भी देखें। फ़ोन दोबारा जोड़ें और पुष्टि करें कि पीला त्रिकोण नहीं है।

**आधिकारिक विक्रेता ड्राइवर स्रोत:**

| ब्रांड | आधिकारिक स्रोत | नोट्स |
|---|---|---|
| Google Pixel | [Google USB Driver](https://developer.android.com/studio/run/win-usb) | manual **Browse my computer for drivers** के लिए ZIP डाउनलोड और unzip करें, या Android Studio के SDK Manager से **Google USB Driver** इंस्टॉल करें। Device Manager में ADB सामान्यतः **Android Composite ADB Interface** और Fastboot **Android Bootloader Interface** दिखाता है। |
| Motorola | [Motorola USB Drivers / Device Manager](https://en-us.support.motorola.com/app/usb-drivers) | Motorola का आधिकारिक Windows ड्राइवर डाउनलोड करें। Driver version के अनुसार Device Manager नाम बदल सकते हैं, पर ADB और Fastboot दोनों बिना पीले त्रिकोण के दिखने चाहिए (अक्सर **Android Composite ADB Interface** या **Android Bootloader Interface**)। |
| OnePlus | [OnePlus USB connection & driver support](https://www.oneplus.com/support/answer/detail/op630) | फ़ोन को **File Transfer** पर रखने पर आधिकारिक OnePlus ड्राइवर installer File Explorer में virtual CD drive की तरह दिख सकता है। Support पृष्ठ पर उपलब्ध होने पर OnePlus के manual driver निर्देशों का लिंक भी है। |
| Xiaomi | [Xiaomi Boot Loader Lock FAQ](https://www.mi.com/global/support/faq/details/KA-07238) और [Mi Unlock tool](https://en.miui.com/unlock/) | Xiaomi का FAQ कहता है कि यदि Windows फ़ोन नहीं देख पाता तो आधिकारिक Mi Unlock tool का driver module खोलें (top-right menu → **Drivers**)। ड्राइवर इंस्टॉल करने के लिए bootloader अनलॉक करना ज़रूरी नहीं है; केवल read-only स्कैन के लिए अनलॉक न करें। |
| Samsung | [Samsung Android USB Driver for Windows](https://developer.samsung.com/android-usb-driver) | Samsung का आधिकारिक ड्राइवर इंस्टॉल करें। ADB सामान्यतः **Samsung Android ADB Interface** या **Android ADB Interface** दिखाता है। Galaxy फ़ोन Fastboot के बजाय Download mode/Odin का उपयोग करते हैं, और RomPilot Odin या Download mode से फ़्लैश नहीं करता। |

**यदि फ़ोन फिर भी न दिखे:** **Developer options → USB debugging** दोबारा जाँचें, USB notification को **File Transfer** पर सेट करें, सत्यापित डेटा केबल के साथ PC के पीछे/मुख्य USB पोर्ट का प्रयास करें, और हब से बचें। ड्राइवर इंस्टॉल करने के बाद फ़ोन दोबारा जोड़ें और ज़रूरत पड़ने पर `adb` रीस्टार्ट करें; driver signature enforcement बंद न करें और अज्ञात ड्राइवर पैक इंस्टॉल न करें।

### `unauthorized` या `authorizing`
- **लक्षण:** डिवाइस की स्थिति `unauthorized` या `authorizing` दिखती है।
- **समाधान:** फ़ोन अनलॉक करें और *"Allow USB debugging?"* पॉप-अप पर **Allow** दबाएँ। यदि पॉप-अप न दिखे, तो **Developer options** में **USB debugging** बंद-चालू करें, **Revoke USB debugging authorisations** दबाएँ, केबल दोबारा लगाएँ, और नया प्रॉम्प्ट स्वीकार करें।

### `offline`
- **लक्षण:** डिवाइस `offline` दिखता है।
- **समाधान:**
  - **USB:** केबल निकालकर दोबारा लगाएँ, दूसरा USB पोर्ट आज़माएँ, या **USB debugging** बंद करके पुनः चालू करें।
  - **Wi-Fi:** सुनिश्चित करें कि फ़ोन और PC एक ही Wi-Fi नेटवर्क पर हैं (बिना client isolation के), **Wireless debugging** बंद-चालू करें, और पोर्ट बदलने पर फिर से पेयर करें।

### `< Android 11` (केवल USB) बनाम `Android 11+` (USB और वायरलेस)
- **Android 10 और उससे पुराने (`< Android 11`) फ़ोन** में Android का अंतर्निर्मित Wireless debugging QR / पेयरिंग-कोड मेनू नहीं होता — ऐसे फ़ोन पर हमेशा **विकल्प A (USB केबल)** का उपयोग करें।
- **Android 11 और नए (`Android 11+`) फ़ोन** पर रीड-ऑनली स्कैन के लिए **USB केबल (`UsbAdb`)** और **Wi-Fi (`WirelessAdb`)** दोनों चलते हैं, लेकिन बूटलोडर/फ़ास्टबूट कार्यों के लिए हर Android संस्करण पर **USB केबल** अनिवार्य है।

### `recovery` या `sideload` स्थिति
- यदि फ़ोन पहले से `recovery` या `sideload` में बूट है, तो RomPilot उन्हें केवल स्थिति संकेतक के रूप में दिखाता है और बूट किए गए Android की प्रॉपर्टी स्कैन करने का प्रयास नहीं करता।

---

## 8. डेटा मिटने और बैकअप से जुड़ी ज़रूरी चेतावनियाँ

> [!CAUTION]
> **किन कार्यों से फ़ोन का पूरा डेटा मिट जाता है:**
> - **बूटलोडर अनलॉक करने** (`fastboot flashing unlock` / `fastboot oem unlock`) से हार्डवेयर सुरक्षा आवश्यकता के रूप में फ़ोन का **सारा उपयोगकर्ता डेटा तुरंत मिट जाता है**।
> - **फ़ैक्टरी स्टॉक फ़र्मवेयर रिस्टोर करने** या **फ़ैक्टरी रीसेट** करने से भी **पूरा डेटा मिट जाता है**।
> - **अनलॉक बूटलोडर के प्रभाव:** बूटलोडर अनलॉक होने पर कई बैंकिंग, भुगतान (UPI / Google Wallet), सरकारी पहचान और DRM स्ट्रीमिंग ऐप काम करना बंद कर सकते हैं। अनलॉक करने से पहले अपने ज़रूरी ऐप जाँच लें।
> - कस्टम या क्षतिग्रस्त सॉफ़्टवेयर इंस्टॉल होने पर **कभी भी बूटलोडर री-लॉक न करें (`S7`)** — इससे फ़ोन स्थायी रूप से ईंट (brick) हो सकता है।

### RomPilot क्या बैकअप लेता है और क्या नहीं

| श्रेणी | बैकअप में शामिल? | सटीक विवरण |
|---|---|---|
| **मीडिया व साझा स्टोरेज फ़ाइलें** | **हाँ** (नियोजित Vault बैकअप: `crates/vault`) | केवल `/sdcard/DCIM`, `/sdcard/Pictures`, `/sdcard/Documents`, और `/sdcard/Download` |
| **इंस्टॉल किए गए Android ऐप और ऐप डेटा** | **नहीं** | ऐप, स्थानीय गेम सेव, ऑफ़लाइन चैट और ऐप डेटाबेस **बैकअप नहीं होते** |
| **सिस्टम सेटिंग्स व Wi-Fi / Bluetooth पेयरिंग** | **नहीं** | डिवाइस प्राथमिकताएँ, लॉक स्क्रीन सेटिंग्स और सहेजे गए नेटवर्क **बैकअप नहीं होते** |
| **साइन-इन खाते** | **नहीं** | Google, वर्क प्रोफ़ाइल और तृतीय-पक्ष लॉगिन **बैकअप नहीं होते** |
| **हार्डवेयर कीस्टोर रहस्य और 2FA** | **नहीं** | Authenticator सीड, पासकी, बैंकिंग बाइंडिंग और हार्डवेयर-समर्थित कुंजियाँ **बैकअप नहीं होतीं** — अनलॉक करने से पहले अपने 2FA कोड निर्यात/ट्रांसफ़र कर लें! |

### डिफ़ॉल्ट और `Nightly` की राइट-डिसेबल्ड स्थिति

- हर डिफ़ॉल्ट रिलीज़ बिल्ड और स्वचालित `Nightly` बिल्ड `default = []` (`real_flash_enabled: false`) के साथ संकलित होता है और **Device Writes: Writes Disabled (Nightly Safe)** दिखाता है।
- डिफ़ॉल्ट या `Nightly` बिल्ड से आपके फ़ोन पर **शून्य (`0`) राइट** ही भेजे जा सकते हैं, और अभी तक RomPilot से **`0` वास्तविक फ़ोन फ़्लैश किए गए हैं**। फ़्लैशिंग वर्कफ़्लो (`Step 5`) केवल ऑप्ट-इन `--features test-flash` टेस्ट बिल्ड के पीछे, हार्डवेयर परीक्षण व स्वामी/बाहरी हस्ताक्षर गेट पूरे होने तक सीमित हैं।
