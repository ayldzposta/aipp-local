# P1 kapsam ve yetki kararları

**Durum: Karar bekleniyor.** Bu form proje sahibinin kapsam kararını kaydetmek için hazırlanmıştır. P1’in bağımsız imzalı kabulü ve R1 üretim onayı mevcut kapıdan yürür.

## 1. Dar P2 kapsamı

**Öneri:** İlk fizibilite adımını, doğrulanmış MIR üzerinde `PreparedMir::run_general` ile çalışan normal skaler dallar, çağrılar ve dönüşlerle sınırla. Mevcut bağımsız Rust denetleyicisini yeniden kullan. Üretim yürütücüsünde her adım için başlatılmış skaler yuvalar ve değerlerini bağlayacak yöntemi teknik incelemecinin açıkça değerlendirmesini iste. [Dar P2 taslağı](P2_NARROW_SCOPE_DECISION.md) · [Denetleyici kanıtı](../evidence/p1-scalar-oracle-reuse/README.md)

| Seçenek | Sonuç |
|---|---|
| Dar kapsamı onayla | Teknik görüşün ardından ayrı P2 başlangıç yetkisine hazır kapsam oluşur. |
| Değiştir | Eklenmesi veya çıkarılması istenen yürütme yollarını yaz. Teknik değerlendirme bu sınırları da kapsar. |
| Ertele | P2 kapsam kararı açık kalır. |

- Proje sahibi kapsam kararı bekliyor.
- Teknik görüş ve kayıt bekliyor.
- Ayrı P2 başlatma yetkisi bekliyor.

## 2. QG-10 standart kütüphane çağrı biçimi

**Öneri:** R1 incelemesinde `length(...)`, `byte_length(...)` ve `abs(...)` nitelemesiz biçimlerini asgari çağrı sözleşmesi olarak değerlendir. Standart modül adını API sınıflandırması olarak kaydet. Nitelemeli çağrı gerekli görülürse istenen kısa veya tam yazımı tek tek belirt. [API tablosu](../conformance/STANDARD_LIBRARY.md) · [Proje CLI kanıtı](../evidence/p1-qg10-project-library/README.md)

| Seçenek | Sonuç |
|---|---|
| Nitelemesiz çağrıyı asgari kabul et | Çalışan biçimler, teknik onayın ardından tam sonuç ölçütleriyle eşlenebilir. |
| Nitelemeli çağrıyı da zorunlu tut | Belirtilen yazımlar şu anda `SEM009` veriyor. Kabul örnekleri ve derleyici düzeltmesi için ayrı yetki gerekiyor. |

Proje sahibi kararı ve gerekli yazımlar bekliyor.

Nitelemesiz biçim için gözlenen ad çözümleme sınırı da incelemeye açık. Dört yerleşik ad üst düzey fonksiyon adı olarak reddediliyor. Yerel değişken adı olarak kullanılabiliyor, ancak yerel değişken üzerinden çağrı reddediliyor. Tek dosya ve proje girişleri üst düzey bildirimde farklı aşamalarda farklı tanı veriyor. Teknik karar, kabul örneğinin hangi girişleri ve tanıları kapsadığını belirlemeli. [48 CLI sonucu](../evidence/p1-qg10-name-binding/README.md)

## 3. LIB-008 örneği ve MIR eksi öneki

**Öneri:** `abs(-3)` girdisini taslaktaki gerçek kaynak örneği olarak koru. `abs(0-3)` aynı sayısal sonucu veren bir karşılaştırma örneği olarak kalsın. MIR’ın `abs(-3)` desteği R1 için zorunlu tutulursa gereken davranış, iki yürütme yolunda da `3\n` ve çıkış kodu 0. [LIB-008 tablosu](../conformance/STANDARD_LIBRARY.md) · [Önekli ifade kanıtı](../evidence/p1-unary-lowering/README.md)

| Seçenek | Sonuç |
|---|---|
| MIR’da tam örneği zorunlu tut | Mevcut `MIR001` kabulü engeller. Önekli ifadenin dönüşümü için yetkili düzeltme gerekir. |
| Tam örneği yorumlayıcıya tahsis et | MIR için onaylanmış sınırlı profili ve kullanılacak sayısal kontrolü açıkça kaydet. |

Proje sahibi kararı ve geçerli yürütme yolları bekliyor.

## 4. RC-01 Decimal literal aralığı

**Öneri:** Aralık dışı Decimal literalı, her iki yürütme yolu için ortak anlamsal denetimde ve literalın kaynak konumunda reddet. Bu kural, geçerli literallarla yapılan aritmetik işlemlerdeki çalışma zamanı taşmasından ayrı değerlendirilir. Mevcut `check` ve `check-project`, `1e6145d` girdisini kabul ediyor. MIR dönüşümü girdiyi erken reddederken yorumlayıcı ancak ifadeye ulaştığında reddediyor. [32 CLI sonucu](../evidence/p1-decimal-literal-stage/README.md)

| Seçenek | Beklenen kabul sonucu |
|---|---|
| Yürütme öncesi ret | Doğrudan kullanım, önce çıktı veren program ve çalışmayan dal içindeki literal, ortak kaynak konumuyla reddedilir. Program çıktısı boş kalır. Teknik inceleme tanı kodunu ve metnini belirler. |
| Değerlendirme sırasında ret | Doğrudan kullanım ve önce çıktı veren program literal değerlendirildiğinde reddedilir. Çalışmayan daldaki literal hata üretmez. MIR yolu için aynı çıktı, tanı ve çıkış kodu gerekir. |

NUM-001-02 negatif örneği için aşama, tanı ve uygulama yetkisi bekliyor. NUM-001-01 için teknik incelemeci ayrıca yuvarlamaya özgü bir negatif örnek veya grubun uygulanabilirliği hakkında gerekçeli görüş vermeli. [NUM-001 kapsam denemesi](../evidence/p1-num001-coverage-trial/README.md)

## 5. AIR-005-A ve SCOPE-CON çevrimdışı profil sınırı

**Öneri:** R1’in çevrimdışı derleyici profilini tam ikili dosya kimliği, etkin Cargo özellikleri ve desteklenen proje komutlarıyla kaydet. AIR-005-A için dış ağ olmadan başarılı proje denetimi ve yürütmesini kullan. SCOPE-CON için sağlayıcı iş parçacıklarının bu profilde yer almadığı iddiasının hangi kanıtla kabul edileceğini teknik incelemeci belirlesin. [Beş yapılandırma ve 45 CLI sonucu](../evidence/p1-offline-build-profile/README.md)

| Profil seçimi | Gerekli teknik kayıt |
|---|---|
| Çevrimdışı derleyici profili | Hangi çıktının R1 adayı olduğunu seç. AIR-005-A için profil sınırını ve negatif örnekleri, CON-001-02 için sağlayıcı iş parçacığı yokluğu kanıtını karara bağla. |
| Sağlayıcı etkin profil | Etkin sağlayıcıyı ve kullanıcıya açık giriş noktasını belirt. Çevrimdışı komutlarda sağlayıcı çağrısının yokluğunu ve etkin sağlayıcı iş parçacıklarının yalıtımını ayrı ayrı doğrula. |

R1 profil seçimi ve teknik görüş bekliyor.

## 6. QG-15 / SYN-002 boş enum sınırı

**Öneri:** R1 `enum` bildiriminde en az bir varyant iste ve yazılı EBNF’yi teknik inceleme sonrasında bu kuralla hizala. Mevcut EBNF varyant listesini isteğe bağlı gösteriyor. `enum E{}` dört CLI yolunda `PAR001` ile reddediliyor. `enum E{A}` ve boş `struct` örnekleri geçiyor. [48 CLI sonucu](../evidence/p1-syn002-list-boundaries/README.md)

| Seçenek | Gerekli kayıt |
|---|---|
| En az bir varyant zorunlu | R1 grameri ve mevcut ret tanısı için açık kapsam kararı, normatif metin değişikliği yetkisi ve onaylı negatif örnek. |
| Boş enum kabul edilir | Boş türün R1 anlamı, derleyici düzeltme yetkisi ve kabul örneği. |

SYN-002 kapsam kararı ve teknik görüş bekliyor.

## 7. LIB-001 / ERR-003 çıktı hatası ve `defer`

Tek bir yazma isteği reddedilip sonraki yazmalara izin verildiğinde yorumlayıcı iki bekleyen `defer` bloğunu çalıştırıyor. Genel ve izlenen MIR, iki kaydı iptal ederek duruyor. İki yol `RUN005` veriyor. Çıktı baytları, tanı metni ve kaynak konumu farklı. [Karşılaştırmalı yürütme kanıtı](../evidence/p1-lib001-cleanup-output/README.md)

Dosya denemesinde iki yürütücü de dönüşte dosya tanıtıcısını serbest bıraktı. Yazma hatası sonrası açık `file_close` adımı, yalnızca yorumlayıcıda `defer` işaretleri arasında gözlendi. Kabul ölçütü, dil düzeyindeki temizleme ile dönüşteki işletim sistemi durumunu ayrı ayrı ölçmeli. [Dosya tanıtıcısı kanıtı](../evidence/p1-fr035-output-file-cleanup/README.md)

| Seçenek | Kabul ölçütü |
|---|---|
| `RUN005` sonrasında `defer` çalışır | Bekleyen blokların çalışma sırası, dış etkileri, ikinci hata ve önceden yazılmış baytların davranışı tanımlanır. |
| `RUN005` sonrasında yürütme hemen durur | Bekleyen bloklar çalışmaz. Önceden yazılmış baytlar ve dönen tanı açıkça tanımlanır. |

Teknik inceleme ret sonrasındaki davranışı, tam tanıyı ve uygulanacak yürütme yollarını belirlemeli. Sonraki davranış değişikliği açık yetki gerektirir.

## 8. PERF / ADR-011 R1 kabul kapsamı

BEN-001 ve BEN-002’ye bağlı 16 mevcut satır R2, R3 veya R8 kapsam incelemesinde. PERF kaydında R1’e bağlı ölçüt bulunmuyor. Kapı, ölçüt listesi boşken PERF’i tamamlanmış saymıyor. [Kapı ve SRS karşılaştırması](../evidence/p1-perf-requirement-binding/README.md)

| Seçenek | Gerekli kabul kararı |
|---|---|
| R1’de eşleştirilmiş performans karşılaştırması zorunlu | Açık ölçüt kimlikleri, Loop MIR giriş noktası, referans ve aday ikilileri, A/A kalibrasyonu, A/B sınırları ve gözden geçirilmiş kanıt kaydı onaylanır. |
| R1’de geliştirme ölçümü olarak kullan | PERF’in R1 uygulanabilirliği ve mevcut boş ölçüt kaydının nasıl çözüleceği teknik görüşle birlikte onaylanır. Sonraki sürüm hedeflerinin tahsisi ayrıca kaydedilir. |

R1 kapsam kararı, ADR-011 teknik görüşü ve ölçüm yetkisi bekliyor. İlk 11 ölçütün bağımsız imzaları, geçiş arşivi bağlamı üzerinden alınır. [İncelemeci görevleri](P1_FIRST_REVIEWER_BRIEFS.md) · [İmza dönüş kontrolü](../evidence/p1-review-return/README.md)
