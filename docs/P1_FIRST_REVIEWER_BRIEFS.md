# İlk P1 inceleme partisi için görev metinleri

Her görev metniyle birlikte aşağıdaki ortak teslim bölümünü ve aynı geçiş arşivinin doğrulanmış kopyasını paylaş. Proje sahibi ilgili rolü atar. İncelemeci, kanıt üretiminden bağımsızlığını ve varsa çıkar çatışmasını bildirir.

## Teknik incelemeci

İlk partideki 11 ölçütün her biri için gereksinim, kayıtlı test ve izin verilen iddia arasında doğrudan bağlantı kur. Özellikle FR-001-B’de iki farklı ayrıştırma hatasının kapsamını, FR-003-B ile FR-012-B’nin ortak girdisini ve FR-015-A’nın kolektör kapsamını değerlendir. İki NFR-018-R1 satırını tek iş parçacığı kararı ve koşullu sağlayıcı yükümlülüğüyle birlikte oku. Her ölçüt için sonucu, gerekçeyi ve varsa eksik bağlantıyı kaydet.

## Kalite incelemecisi

11 ölçütün arşivde bağlı olan kontrollerini bağımsız olarak yeniden üret. Çıkış kodu, standart çıktı, tanı kodu, kaynak aralığı ve hata metnini ilgili ölçütün beklenen sonucuyla karşılaştır. FR-015-A’da korunan ve geri kazanılan nesneleri ayrı ayrı kontrol et. Her ölçüt için kullandığın komutları, araç sürümlerini, sonucu ve sapmaları kaydet.

## Güvenlik incelemecisi

11 ölçütün her biri için reddetme, yürütme sınırı veya bellek güvenliği iddiasının kanıtla ne ölçüde desteklendiğini değerlendir. Geçersiz UTF-8 ve tip girdilerine ilişkin ret kanıtına, FR-015-A’nın gözlem sınırına ve NFR-018-R1’deki worker ve mesaj API kapsamına odaklan. Sağlayıcı izolasyonu ile genel kök doğruluğuna ilişkin açık yükümlülükleri kaydet. Her ölçüt için sonucu, kalan riski ve gerekiyorsa ek kanıtı belirt.

## Ortak teslim

- **Kanıt kimliği.** Geçiş ZIP’i SHA-256 `acd9f2a5ecbe130dc9025b8bc16a0961fff0f82c5be5a3e0dff27638894c955e`. İmza bağlamı `5772d97f2dfb54402611a5848c6685c63b0f884dd1c5c177714a03f1e53248a4`. [Rol ve hedef listesi](../evidence/p1-first-review-batch/targets.csv) · [İnceleme sırası ve ölçüt notları](P1_CRITERION_REVIEW_QUEUE.md)
- **11 ölçüt.** FR-001-B, FR-002-B, FR-003-B, FR-004-B, FR-005-B, FR-007-4, FR-012-B, FR-015-A, FR-018-B, NFR-018-R1-A ve NFR-018-R1-B.
- **Teslim biçimi.** Ölçüt kimliği başına karar, dayanak ve açık itirazı kısa bir notta ver. Yalnızca olumlu bulgular için ilgili hedefe, atanmış rolüne ve bu bağlama ait Ed25519 `APPROVE` kaydını imzala. Özel anahtar sende kalır. Yetkilendirme kaydı için açık anahtarını sağla. [Atama ve imza biçimi](../evidence/p1-first-review-batch/README.md) · [Arşiv ön kontrolü](../evidence/p1-review-batch-check/README.md)
- **Kabul kapsamı.** Bu parti 11 ölçütün incelemesiyle sınırlı. SCOPE-CON kapsam kararı ve R1 üretim onayı ayrı açık işlemlerdir. [Kapsam ve imza kuralları](../conformance/atomic_gate.py#L113)
