# **AI++ — Universal AI-Native Programming Language**

## **Software Requirements Specification (SRS) v1.0.0-rc.1**

A++ projesini **AI++** olarak yeniden yapılandırıyoruz. Yeni tasarımda yapay zekâ, sonradan eklenen bir yardımcı araç değil, programlama dilinin tasarım felsefesinin, mimarisinin, standart kütüphanesinin ve geliştirici ekosisteminin temel bileşenlerinden biri olacaktır.

Bununla birlikte AI++, yalnızca yapay zekâ uygulamaları geliştirmek için kullanılan bir dil olmayacaktır. Geleneksel yazılım geliştirme ile yapay zekâ tabanlı yazılım geliştirmeyi birleştiren, genel amaçlı, evrensel bir programlama dili olacaktır.

| Doküman bilgisi   | Açıklama                                 |
| ----------------- | ---------------------------------------- |
| Proje adı         | AI++ Programming Language                |
| Önceki proje adı  | A++                                      |
| Teknik adı        | aiplus                                   |
| Doküman versiyonu | 1.0.0-rc.1                               |
| Doküman tarihi    | 30 Kasım 2026                            |
| Doküman türü      | Software Requirements Specification      |
| Proje kategorisi  | Universal AI-Native Programming Language |
| Dosya uzantısı    | `.aipp`                                  |
| CLI komutu        | `aiplus`                                 |
| Hedef pazar       | Global                                   |
| Lisans            | Apache 2.0 – önerilen                    |
| Geliştirme modeli | Open Source + Commercial Ecosystem       |
| Doküman durumu    | Release Candidate – APPROVAL BLOCKED           |

## 0. Sürüm kontrolü ve normatif kapsam

- Önceki SRS: 0.9.4; review: 0.9.0; yeni SRS: 1.0.0-rc.1; tarih: 30 Kasım 2026.
- Kaynak: REQ(1).md ve Quality Gate F-01, F-02, F-11–F-14, F-26, F-27, F-62, F-63.
- Durum: önerilen teknik baseline; ürün sahibi onayı ve uygulama testleri bekleniyor.
- MUST bağlayıcı, SHOULD gerekçeli sapmaya açık, MAY isteğe bağlıdır. Ürün genelindeki öncelikler tek başına MVP taahhüdü değildir.
- §9.9–9.12, §10.3, §11.1, §17.1–17.3 ve §34–50 bu sürümün normatif çekirdek profilidir. Çelişen eski örnekler veya genel özellik tabloları karşısında bu profil geçerlidir. Profil dışındaki syntax ve API örnekleri konsepttir; henüz desteklenmeyen özellikler açık diagnostic ile reddedilir.
- Rust/LLVM, GC ve monomorphization bu revizyonun önerilen tasarım kararlarıdır; performans ve uygulanabilirlik PoC ile doğrulanacaktır.

## **1. Proje vizyonu**

# **AI++**

## **Universal AI-Native Programming Language**

### **One Language. Human and Artificial Intelligence. Unlimited Possibilities.**

Tek dil. İnsan ve yapay zekâ. Sınırsız olanaklar.

## **2. Projenin temel hedefleri**

AI++ aşağıdaki on temel özellik üzerine inşa edilmelidir.

| Tasarım ilkesi     | Hedef                                                             |
| ------------------ | ----------------------------------------------------------------- |
| AI-Native          | Yapay zekânın mimariye doğrudan entegrasyonu                      |
| Universal          | Genel amaçlı, platform bağımsız programlama                       |
| Human-Friendly     | İnsan tarafından kolay okunabilir kod                             |
| AI-Friendly        | Yapay zekâ tarafından kolay üretilebilir ve analiz edilebilir kod |
| Easy to Learn      | Düşük öğrenme eşiği                                               |
| High Performance   | Native makine kodu ve yüksek performans                           |
| Safe by Default    | Varsayılan bellek, tip ve işlem güvenliği                         |
| Resource Efficient | Düşük CPU, RAM ve disk tüketimi                                   |
| Offline First      | İnternet olmadan geliştirme ve lokal AI kullanımı                 |
| Commercial Ready   | Kurumsal ve ticari uygulamalara uygunluk                          |

**Global slogan önerisi:**

> Code Less. Think More. Build Anything.

AI++ projesinin temel amacı geliştiricinin daha az kod yazarak, daha güvenli, daha hızlı ve daha kapsamlı uygulamalar geliştirebilmesini sağlamaktır.

## **3. Mevcut programlama dillerinin eksiklikleri ve rekabet analizi**

| Programlama dili | Güçlü yönü                      | Zayıf yönü                           | AI++ çözüm yaklaşımı         |
| ---------------- | ------------------------------- | ------------------------------------ | ---------------------------- |
| C                | Performans                      | Bellek güvenliği                     | Güvenli native kod           |
| C++              | Performans ve esneklik          | Karmaşık dil yapısı                  | Minimal syntax               |
| Java             | Kurumsal ekosistem              | Boilerplate, JVM maliyeti            | Hafif runtime                |
| C#               | Geliştirici üretkenliği         | Runtime bağımlılığı                  | Bağımsız binary              |
| Python           | Kolay öğrenme, AI ekosistemi    | Saf Python performansı               | Native compilation           |
| JavaScript       | Evrensel web desteği            | Örtük tip dönüşümleri                | Strong static typing         |
| TypeScript       | Modern tip sistemi              | Tiplerin çalışma zamanında silinmesi | Runtime güvenliği            |
| Go               | Sadelik, concurrency            | Tekrarlanan hata kontrolleri         | Result tabanlı hata yönetimi |
| Rust             | Güvenlik ve performans          | Ownership öğrenme zorluğu            | Otomatik bellek yönetimi     |
| Kotlin           | Modern syntax                   | Bazı platformlarda runtime maliyeti  | Native ve hafif mimari       |
| Swift            | Performans                      | Apple ağırlıklı ekosistem            | Platform tarafsızlığı        |
| Dart             | UI geliştirme                   | Flutter ağırlıklı kullanım           | Genel amaçlı mimari          |
| Zig              | Sistem programlama              | Manuel bellek yönetimi               | Güvenli otomatik yönetim     |
| Julia            | Bilimsel hesaplama              | İlk çalıştırma gecikmeleri           | Hızlı uygulama başlangıcı    |
| Mojo             | AI ve sayısal performans hedefi | Genç ekosistem                       | Genel amaçlı AI entegrasyonu |
| Haskell          | Güçlü tip sistemi               | Öğrenme zorluğu                      | Sade fonksiyonel programlama |

### **3.1. AI++ rekabet stratejisi**

AI++ için hedeflenen özelliklerin karşılaştırılması:

Stratejik özellik karşılaştırması — AI++ sütunu tasarım hedeflerini göstermektedir.

| **Özellik**              | **Python** | **Rust** | **Go** | **AI++** |
| ------------------------ | ---------- | -------- | ------ | -------- |
| Kolay öğrenme            |            |          |        |          |
| Native performans        |            |          |        |          |
| Statik tip kontrolü      |            |          |        |          |
| Otomatik bellek yönetimi |            |          |        |          |
| Bellek güvenliği         |            |          |        |          |
| AI ekosistemi            |            |          |        |          |
| Yerleşik AI API          |            |          |        |          |
| Intent programlama       |            |          |        |          |
| Agent dil yapısı         |            |          |        |          |
| AI compiler entegrasyonu |            |          |        |          |
| Offline geliştirme       |            |          |        |          |
| Tek binary dağıtımı      |            |          |        |          |
| Yerleşik paket yönetimi  |            |          |        |          |

&#x20;Güçlü / mevcut Kısmi Yerleşik değil / zayıf

Bu tablo niteliksel bir tasarım karşılaştırmasıdır; performans benchmark sonucu değildir. Mevcut diller de harici kütüphaneler ve AI araçlarıyla benzer özellikler kazanabilir.

## **4. AI++ Design Constitution — Tasarım anayasası**

AI++ dilinin geliştirilmesi sırasında aşağıdaki ilkeler korunmalıdır.

| ID     | İlke                   | Açıklama                                              |
| ------ | ---------------------- | ----------------------------------------------------- |
| DC-001 | Simplicity First       | Sadelik her şeyden önce gelir                         |
| DC-002 | AI-Native              | AI başlangıçtan itibaren mimaride bulunur             |
| DC-003 | AI Optional            | AI kullanımı zorunlu değildir                         |
| DC-004 | Safety First           | Güvenlik performansa feda edilmez                     |
| DC-005 | Deterministic Core     | Dil çekirdeği kesin kurallarla çalışır                |
| DC-006 | Human Readable         | Kod insanlar tarafından anlaşılabilir olmalıdır       |
| DC-007 | Machine Readable       | Kod yapay zekâ tarafından analiz edilebilir olmalıdır |
| DC-008 | Explicit Behavior      | Gizli ve beklenmeyen davranışlardan kaçınılır         |
| DC-009 | Minimal Syntax         | Gereksiz anahtar kelimeler oluşturulmaz               |
| DC-010 | No Vendor Lock-In      | Belirli bir şirkete bağımlılık oluşturulmaz           |
| DC-011 | Offline First          | Çevrimdışı geliştirme desteklenir                     |
| DC-012 | Privacy First          | Kullanıcı verileri varsayılan olarak korunur          |
| DC-013 | Secure by Default      | Varsayılan ayarlar güvenlidir                         |
| DC-014 | One Toolchain          | Bütünleşik geliştirme araçları                        |
| DC-015 | Portable by Design     | Platform bağımsız tasarım                             |
| DC-016 | Backward Compatibility | Geriye dönük uyumluluk                                |
| DC-017 | Open Ecosystem         | Açık kaynak ve genişletilebilirlik                    |
| DC-018 | Resource Efficiency    | Minimum kaynak tüketimi                               |
| DC-019 | Human Control          | AI işlemlerinde insan kontrolü                        |
| DC-020 | Verifiable AI          | AI çıktılarının doğrulanabilirliği                    |

## **5. Universal Programming Architecture**

AI++ uzun vadede aşağıdaki sektörlerde kullanılabilmelidir.

| Kullanım alanı             | Öncelik | Hedef sürüm |
| -------------------------- | ------- | ----------- |
| CLI uygulamaları           | Kritik  | MVP         |
| Otomasyon                  | Kritik  | MVP         |
| AI uygulamaları            | Kritik  | MVP / 1.0   |
| Lokal LLM uygulamaları     | Kritik  | 1.0         |
| Backend                    | Kritik  | 1.0         |
| REST API                   | Kritik  | 1.0         |
| AI Agent                   | Yüksek  | 1.x         |
| Microservices              | Yüksek  | 1.x         |
| Kurumsal uygulamalar       | Yüksek  | 1.x         |
| WebAssembly                | Yüksek  | 1.x         |
| Web frontend               | Yüksek  | 2.x         |
| Desktop                    | Yüksek  | 2.x         |
| Mobile                     | Orta    | 2.x         |
| Machine Learning           | Yüksek  | 2.x         |
| Bilimsel hesaplama         | Orta    | 2.x         |
| Embedded / IoT             | Orta    | 3.x         |
| GPU Computing              | Orta    | 3.x         |
| Gaming                     | Orta    | 3.x         |
| İşletim sistemi geliştirme | Düşük   | 3.x sonrası |

## **6. Genel dil özellikleri**

| Özellik                     | AI++ tasarım kararı            |
| --------------------------- | ------------------------------ |
| Language Category           | Universal AI-Native            |
| Programming Model           | Hybrid Programming             |
| Execution Model             | Native AOT Compilation         |
| Interpreter                 | Evet                           |
| REPL                        | Evet                           |
| Type System                 | Strong Static Typing           |
| Type Inference              | Evet                           |
| Memory Management           | Automatic Managed Memory       |
| Memory Safety               | Varsayılan                     |
| Null Safety                 | Varsayılan                     |
| Immutability                | Varsayılan                     |
| Procedural Programming      | Evet                           |
| Object-Oriented Programming | Evet                           |
| Functional Programming      | Evet                           |
| Generic Programming         | Evet                           |
| Declarative Programming     | Evet                           |
| Intent-Based Programming    | Evet                           |
| Agent-Oriented Programming  | Evet                           |
| Contract-Based Programming  | Evet                           |
| Probabilistic Programming   | AI işlemleriyle sınırlı destek |
| Async / Await               | Evet                           |
| Structured Concurrency      | Evet                           |
| Parallel Programming        | Evet                           |
| Native AI API               | Evet                           |
| AI Provider Abstraction     | Evet                           |
| Local AI                    | Evet                           |
| Cloud AI                    | Evet                           |
| Offline Compilation         | Evet                           |
| WebAssembly                 | Evet                           |
| Cross-Compilation           | Evet                           |
| Package Manager             | Yerleşik                       |
| Testing Framework           | Yerleşik                       |
| Formatter                   | Yerleşik                       |
| Linter                      | Yerleşik                       |
| Debugger                    | Yerleşik entegrasyon           |
| AI Code Generation          | Evet                           |
| AI Code Optimization        | Evet                           |
| AI Security Analysis        | Evet                           |
| Self-Healing Code           | Kontrollü                      |
| Unicode                     | UTF-8                          |
| File Extension              | `.aipp`                        |
| CLI                         | `aiplus`                       |

## **7. Hybrid Intelligence Programming Model**

AI++ dilinin en önemli mimari farklılığı üç programlama modelini birlikte desteklemesidir.

**Deterministic**

Geleneksel ve kesin kurallı programlama.

**AI-Native**

Yapay zekâ tabanlı, olasılıksal işlemler.

**Hybrid**

Klasik kod ve AI'ın kontrollü birlikteliği.

### **7.1. Deterministic Programming**

Geleneksel programlama işlemleri yapay zekâya ihtiyaç duymadan çalışmalıdır.

```
fn calculateTotal(price: Decimal, quantity: Int)
    -> Decimal {

    return price * quantity
}
```

Matematiksel işlemler, finansal hesaplamalar, veritabanı işlemleri, yetkilendirme ve güvenlik kontrolleri AI kararına bırakılmamalıdır.

### **7.2. AI-Native Programming**

```
import std.ai

let model = ai.model("local:default")

let response = model.ask(
    "Summarize this document"
)?

print(response)
```

### **7.3. Hybrid Programming**

```
import std.ai

struct Invoice {
    company: String
    amount: Decimal
    currency: String
}

let invoice = ai.extract[Invoice](document)?

let tax = invoice.amount * 0.20d

print(tax)
```

Burada belge analizi AI tarafından, matematiksel hesaplama ise klasik compiler tarafından gerçekleştirilir.

## **8. Functional Requirements — Fonksiyonel gereksinimler**

Öncelik tanımları:

- **MUST:** Zorunlu gereksinim.
- **SHOULD:** Yüksek öncelikli gereksinim.
- **MAY:** İleri sürümlerde değerlendirilebilir.

### **8.1. Core Language Requirements**

| ID     | Gereksinim                     | Öncelik |
| ------ | ------------------------------ | ------- |
| FR-001 | Minimal ve tutarlı syntax      | MUST    |
| FR-002 | Statik tip kontrolü            | MUST    |
| FR-003 | Type inference                 | MUST    |
| FR-004 | Değişken ve sabit tanımlama    | MUST    |
| FR-005 | Fonksiyonlar                   | MUST    |
| FR-006 | Lambda expressions             | MUST    |
| FR-007 | Struct ve enum                 | MUST    |
| FR-008 | Generics                       | MUST    |
| FR-009 | Interface                      | MUST    |
| FR-010 | Composition                    | MUST    |
| FR-011 | Pattern matching               | MUST    |
| FR-012 | Null safety                    | MUST    |
| FR-013 | Result tabanlı hata yönetimi   | MUST    |
| FR-014 | Modüler programlama            | MUST    |
| FR-015 | Otomatik bellek yönetimi       | MUST    |
| FR-016 | Bounds checking                | MUST    |
| FR-017 | String interpolation           | MUST    |
| FR-018 | Unicode desteği                | MUST    |
| FR-019 | Structured concurrency         | SHOULD  |
| FR-020 | Async/await                    | SHOULD  |
| FR-021 | Multithreading                 | SHOULD  |
| FR-022 | C ABI interoperability         | MUST    |
| FR-023 | Python interoperability        | SHOULD  |
| FR-024 | JavaScript interoperability    | SHOULD  |
| FR-025 | WebAssembly                    | SHOULD  |
| FR-026 | Cross-compilation              | SHOULD  |
| FR-027 | Reflection                     | MAY   |
| FR-028 | Compile-time execution         | SHOULD  |
| FR-029 | SIMD                           | SHOULD  |
| FR-030 | GPU computing                  | MAY   |
| FR-031 | Kontrollü unsafe blokları      | SHOULD  |
| FR-032 | Decimal veri tipi              | MUST    |
| FR-033 | REPL                           | SHOULD  |
| FR-034 | Incremental compilation        | SHOULD  |
| FR-035 | Deterministik kaynak temizleme | MUST    |
| FR-036 | Design by Contract             | SHOULD  |
| FR-037 | Effect system                  | SHOULD  |
| FR-038 | Native shared library üretimi  | SHOULD  |
| FR-039 | Static linking                 | SHOULD  |
| FR-040 | Explicit resource management   | MUST    |

### **8.2. AI-Native Functional Requirements**

| ID      | Gereksinim                        | Öncelik |
| ------- | --------------------------------- | ------- |
| AIR-001 | Yerleşik AI standart kütüphanesi  | MUST    |
| AIR-002 | Universal AI provider interface   | MUST    |
| AIR-003 | Local LLM desteği                 | MUST    |
| AIR-004 | Cloud LLM desteği                 | MUST    |
| AIR-005 | AI olmadan derleme                | MUST    |
| AIR-006 | Deterministik compiler            | MUST    |
| AIR-007 | AI çıktılarının tip doğrulaması   | MUST    |
| AIR-008 | AI kaynak kodu üretimi            | SHOULD  |
| AIR-009 | Intent-based programming          | SHOULD  |
| AIR-010 | AI hata analizi                   | MUST    |
| AIR-011 | AI kod optimizasyonu              | SHOULD  |
| AIR-012 | AI test üretimi                   | SHOULD  |
| AIR-013 | AI dokümantasyon üretimi          | SHOULD  |
| AIR-014 | Agent programming                 | SHOULD  |
| AIR-015 | AI sandbox                        | MUST    |
| AIR-016 | AI permission management          | MUST    |
| AIR-017 | Token kontrolü                    | MUST    |
| AIR-018 | AI maliyet kontrolü               | MUST    |
| AIR-019 | Model değiştirme                  | MUST    |
| AIR-020 | Audit logging                     | MUST    |
| AIR-021 | AI response caching               | SHOULD  |
| AIR-022 | Kaynak kodu gizliliği             | MUST    |
| AIR-023 | Human approval mechanism          | MUST    |
| AIR-024 | Prompt injection risk kontrolleri | MUST    |
| AIR-025 | AI kod versiyonlama               | MUST    |
| AIR-026 | Contract-based AI                 | SHOULD  |
| AIR-027 | AI fallback mekanizması           | MUST    |
| AIR-028 | Prompt versiyonlama               | MUST    |
| AIR-029 | Model versiyonlama                | MUST    |
| AIR-030 | Structured output                 | MUST    |
| AIR-031 | Multimodal AI                     | SHOULD  |
| AIR-032 | MCP entegrasyonu                  | SHOULD  |
| AIR-033 | RAG desteği                       | SHOULD  |
| AIR-034 | AI benchmarking                   | SHOULD  |
| AIR-035 | Tekrarlanabilir derleme           | MUST    |
| AIR-036 | AI code migration                 | MAY   |
| AIR-037 | Multi-agent orchestration         | MAY   |
| AIR-038 | Hassas veri maskeleme             | MUST    |
| AIR-039 | Embedding desteği                 | SHOULD  |
| AIR-040 | Vector database interface         | SHOULD  |
| AIR-041 | Streaming AI responses            | SHOULD  |
| AIR-042 | AI timeout ve cancellation        | MUST    |
| AIR-043 | AI model capability detection     | MUST    |
| AIR-044 | AI kullanım politikaları          | MUST    |
| AIR-045 | AI model routing                  | SHOULD  |
| AIR-046 | AI hallucination risk kontrolleri | SHOULD  |
| AIR-047 | AI response provenance            | SHOULD  |
| AIR-048 | Tool calling                      | SHOULD  |
| AIR-049 | AI evaluation framework           | SHOULD  |
| AIR-050 | AI mock provider                  | MUST    |

## **9. AI++ Language Syntax Specification**

Aşağıdaki örnekler önerilen sözdizimini göstermektedir. Henüz çalışan bir compiler tarafından doğrulanmış değildir.

### **9.1. Hello World**

`hello.aipp`

```
fn main() {
    print("Hello, AI++!")
}
```

Çalıştırma:

```
aiplus run hello.aipp
```

Derleme:

```
aiplus build hello.aipp
```

### **9.2. Değişkenler**

```
let language = "AI++"
let version = "0.1.0"
let aiEnabled = true

var counter = 0
counter += 1
```

### **9.3. Veri tipleri**

| Veri tipi      | Açıklama                 |
| -------------- | ------------------------ |
| Int            | 64-bit tam sayı          |
| Int8 – Int64   | Sabit boyutlu tam sayı   |
| UInt8 – UInt64 | İşaretsiz tam sayı       |
| Float32        | 32-bit kayan nokta       |
| Float64        | 64-bit kayan nokta       |
| Decimal        | Hassas ondalık hesaplama |
| Bool           | Boolean                  |
| String         | UTF-8 metin              |
| Rune           | Unicode scalar value     |
| Byte           | 8-bit veri               |
| List[T]        | Dinamik liste            |
| Array[T,N]     | Sabit boyutlu dizi       |
| Map[K,V]       | Anahtar-değer            |
| Set[T]         | Benzersiz değerler       |
| Tuple          | Birleşik veri            |
| T?             | Optional                 |
| Result[T,E]    | Başarı veya hata         |
| Unit           | Boş dönüş değeri         |

AI işlemleri için özel tipler, çekirdek dilin karmaşıklaşmasını engellemek amacıyla `std.ai` içerisinde tanımlanmalıdır.

| AI tipi       | Açıklama                          |
| ------------- | --------------------------------- |
| AIModel       | Model bağlantısı                  |
| AIResponse[T] | Tip kontrollü AI cevabı           |
| Prompt        | Prompt tanımı                     |
| Embedding     | Vektör gösterimi                  |
| TokenUsage    | Token tüketimi                    |
| AITool        | AI tarafından kullanılabilir araç |
| Agent         | AI Agent                          |
| AIContext     | Model bağlamı                     |
| AIError       | AI işlem hataları                 |
| AIUsage       | Kullanım ve maliyet bilgisi       |

### **9.4. Fonksiyonlar**

```
fn add(a: Int, b: Int) -> Int {
    return a + b
}
```

### **9.5. Fonksiyonel programlama**

```
let numbers = [1, 2, 3, 4, 5]

let result = numbers
    .filter(n => n > 2)
    .map(n => n * 10)
    .sum()

print(result)
```

### **9.6. Null safety**

```
let username: String? = none

let displayName = username ?? "Guest"
```

### **9.7. Hata yönetimi**

```
fn divide(a: Int, b: Int)
    -> Result[Int, String] {

    if b == 0 {
        return Err("Division by zero")
    }

    return Ok(a / b)
}
```

### **9.8. Object-oriented programming**

```
struct Person {
    name: String
    age: Int
}

impl Person {
    fn greet(self) {
        print("Hello, {self.name}")
    }
}
```

Derin inheritance hiyerarşileri yerine composition kullanılmalıdır.

### 9.9. Normatif lexical ve syntax profili (FR-001, F-11)

**SYN-001 (MUST):** Kaynak UTF-8 olmalıdır; geçersiz UTF-8 lexical hatadır. CRLF ve LF eşdeğerdir. İlk profil identifier için ASCII `[A-Za-z_][A-Za-z0-9_]*` kullanır; Unicode metin ve Rune desteklenir, Unicode identifier sonraki profildir. Anahtar kelimeler case-sensitive ve rezerve edilmiştir. `//` satır sonuna kadar yorumdur. Lexer en uzun geçerli token'ı seçer. String kaçışları `\n`, `\r`, `\t`, `\\`, `\"` ile sınırlıdır; geçersiz kaçış hatadır. Sayılar decimal tabanlıdır; işaret ayrı operatördür. Decimal literal `d` son eki taşır. Newline, parantez/köşeli parantez dışında ve tamamlanmış statement sonunda ayırıcıdır; açık operatör, virgül veya sonraki satırda `.` ile devam eden ifade bölünmez. `{` öncesinde ve `else` öncesinde newline ayırıcı değildir. Struct alanları, record initializer alanları ve enum üyeleri virgül veya newline ile ayrılır. Açılış süslü parantezinden sonraki newline SEP olabilir; ardışık SEP tek ayırıcıya normalize edilir. Boş satırlar ek statement oluşturmaz. Record constructor yalnız ID ardından `{ ID :` lookahead ile tanınır; boş struct için `Type()` kullanılır. Koşul ve döngü gövdesi bu lookahead yoksa block olarak ayrıştırılır. Semicolon açık ayırıcıdır. Boş satırlar yok sayılır.

**SYN-002 (MUST):** Aşağıdaki EBNF çekirdek parser sözleşmesidir. `SEP` normalize edilmiş statement ayırıcı; `ID`, `INT`, `FLOAT`, `DEC`, `STRING` lexer token'larıdır. INT rakam dizisi; FLOAT rakamlar, nokta, rakamlar; DEC INT veya FLOAT ardından `d`; STRING çift tırnaklı, kaçışlı ve ham newline içermeyen metindir. `ID` rezerve kelimeleri içermez. EBNF'deki köşeli parantez opsiyon, süslü parantez tekrar anlamındadır; tırnaklı olanlar gerçek token'dır.

```ebnf
program = { SEP | declaration [SEP] } ;
declaration = import | function | structure | enumeration | implementation ;
import = "import" ID { "." ID } ;
function = "fn" ID [generic] "(" [params] ")" ["->" type] block ;
generic = "[" ID { "," ID } "]" ;
params = param { "," param } ;
param = ID ":" type | "self" ;
structure = "struct" ID [generic] "{" { SEP } [fields] "}" ;
fields = field { member_sep field } [member_sep] ;
member_sep = "," { SEP } | SEP { SEP } ;
field = ID ":" type ;
enumeration = "enum" ID [generic] "{" { SEP } variant { member_sep variant } [member_sep] "}" ;
variant = ID ["(" type { "," type } ")"] ;
implementation = "impl" ID "{" { SEP | function [SEP] } "}" ;
type = ID ["[" typearg { "," typearg } "]"] ["?"] ;
typearg = type | INT ;
block = "{" { SEP } [statement { SEP statement } { SEP }] "}" ;
statement = binding | assignment | return | conditional | loop | cleanup | expression ;
binding = ("let" | "var") ID [":" type] "=" expression ;
assignment = ID ("=" | "+=" | "-=") expression ;
return = "return" [expression] ;
conditional = "if" expression block ["else" (block | conditional)] ;
loop = "while" expression block | "for" ID "in" expression block ;
cleanup = "defer" block ;
expression = coalesce ;
coalesce = logic_or ["??" coalesce] ;
logic_or = logic_and { "||" logic_and } ;
logic_and = equality { "&&" equality } ;
equality = comparison [("==" | "!=") comparison] ;
comparison = range [("<" | "<=" | ">" | ">=") range] ;
range = sum [(".." | "..=") sum] ;
sum = product { ("+" | "-") product } ;
product = unary { ("*" | "/" | "%") unary } ;
unary = ("!" | "-") unary | postfix ;
postfix = primary { "." ID | "(" [args] ")" | "[" expression "]" | "?" } ;
args = expression { "," expression } ;
primary = record | ID | INT | FLOAT | DEC | STRING | "true" | "false" | "none" | "self" | "(" expression ")" | "[" [args] "]" ;
record = ID "{" { SEP } record_field { member_sep record_field } [member_sep] "}" ;
record_field = ID ":" expression ;
```

Rezerve kelimeler: import, fn, struct, enum, impl, self, let, var, return, if, else, while, for, in, defer, true, false, none, intent, description, require, ensure, invariant, effects, pure, agent, unsafe, match, interface, async, await. Son sekiz özellik ve intent/contract sözdizimi ilgili release profilinde ayrıca genişletilir. Generic fonksiyon çağrıları ilk profilde inference ile yapılır; `ai.extract[Invoice]` örneği genişletilmiş profil için saklanır. Lambda, interpolation, Rune ve tuple literal sözdizimi bu çekirdek gramerin dışında olup v1 genişletme spesifikasyonunda tanımlanacaktır. `self` yalnızca impl metodunun ilk parametresidir. Dosya düzeyinde yalnızca declaration; executable statement `main` içinde bulunur (REPL istisnası). `fn main()` Unit döndürür. Parser hata durumunda kaynak aralığı ve hata kodu üretir.

**SYN-003 (MUST):** Operatör önceliği EBNF sırasıdır; `??` sağa, aritmetik ve mantıksal zincirler sola birleşir. Karşılaştırma ve range zincirleri yasaktır. Operand ve argümanlar soldan sağa değerlendirilir; `&&`, `||`, `??` short-circuit uygulanır. Assignment ifade değildir.

R1 record alanları tam ve tekil olmalıdır; bilinmeyen, eksik, tekrar eden veya yanlış tipli alan compile error üretir. Alan ifadeleri kaynak sırasıyla değerlendirilir. Generic record tipi beklenen tip ve alanlardan çıkarılır; belirsizlik reddedilir. Boş struct `Type()` ile oluşturulur. Enum erişimi `Type.Variant` (payload yok) veya `Type.Variant(args)` (payload var); arity ve tip kontrolü zorunludur. Tuple ve Rune literal R8 genişletme grameri onaylanana kadar reddedilir; Rune değerleri std.string API üzerinden sağlanır.

Kabul: golden token/AST testleri; `1+2*3` sonucu 7; `a < b < c` reddedilir; hatalı UTF-8 ve kapanmamış string diagnostic üretir. Interpreter ve AOT aynı sonuçları vermelidir.

### 9.10. Tip sistemi (FR-002/003/008/012, F-12/F-63)

- **TYP-001 MUST:** Statik, nominal struct/enum; generic tipler invariant; tuple yapısal; Bool yalnızca Bool koşulunda kullanılır. Int = Int64; Byte = UInt8. Binding `let` yeniden atanamaz, `var` atanabilir; bu derin nesne değişmezliği garantisi değildir.
- **TYP-002 MUST:** Fonksiyon parametreleri ve dönüş tipi açık yazılır; dönüş tipi yoksa Unit. Yerel inference initializer ve beklenen tip üzerinden çalışır. Çözülemeyen veya birden fazla çözümü olan inference derleme hatasıdır. Recursive fonksiyon imzaları açık olmalıdır. `none`, boş liste ve bağlamsız generic constructor açık tip gerektirir.
- **TYP-003 MUST:** Generics compile-time monomorphization ile gerçekleştirilir; her somut tip kombinasyonu ayrı specialization oluşturur. Generic gövde tip kontrolünden geçer; desteklenmeyen operasyon hata verir. Sonsuz specialization zinciri diagnostic ile reddedilir. Generic ABI dışa aktarılmaz; somut C uyumlu wrapper gerekir. Interface dispatch ve constraint syntax ayrı genişletme profilinde tanımlanacaktır.
- **TYP-004 MUST:** `T?` = Some(T) veya None; null pointer safe dilde değer değildir. `??` sol operand Some ise iç değeri, değilse aynı T tipindeki sağ operandı döndürür. `Result[T,E]` nominal Ok(T)/Err(E) enumudur. Optional ile Result örtük dönüştürülmez.
- **TYP-005 MUST:** Integer literal bağlam yoksa Int, float Float64, decimal Decimal. Örtük daraltma ve integer/float dönüşümü yoktur; temsil edilebilir literal bağlamsal tip alabilir. Decimal × Int işlemi Int değerini Decimal'a kesin dönüştürür. Integer overflow, sıfıra bölme ve Int minimum / -1 panic üretir; integer division sıfıra doğru yuvarlanır. Float IEEE 754 binary32/64; fast-math varsayılan kapalı. Decimal için önerilen ilk profil 34 anlamlı basamak, half-even rounding, decimal128 sonlu değer aralığı; overflow ve sıfıra bölme panic. Decimal kütüphane uygunluğu PoC ile doğrulanır.
- **TYP-006 MUST:** `List[T]` literal homojen; boş liste bağlam gerektirir. Index Int ve bounds check zorunludur. Range Int uçları ile oluşturulur, artan sırada iterasyon; ters aralık boş, `..` sonu hariç, `..=` dahil. `for` ilk profilde List ve Range üzerinde çalışır. Equality ilk profilde aynı tipte sayılar, Bool, String ve Rune için tanımlıdır; diğer tiplerde açık destek gerekir.

Kabul: pozitif/negatif typechecker fixture'ları; `let x: Int = "a"` ve `if 1` reddedilir; `let x: String? = none` kabul edilir; `let x = none` reddedilir; aynı generic iki somut tipte ayrı specialization üretir. Sayısal sınır testleri interpreter/AOT eşdeğerliğini doğrular.

### 9.11. Hata semantiği (FR-013, F-14)

- **ERR-001 MUST:** Beklenen operasyon hataları Result ile ifade edilir. `expr?`, Result Ok değerini açar; Err ise mevcut fonksiyondan aynı E tipiyle erken döner. Fonksiyon dönüşü Result değilse veya E uyuşmazsa compile error. Optional üzerinde `?` ilk profilde yasaktır.
- **ERR-002 MUST:** Panic, programlama hatasıdır; normal Result hatası değildir. Bounds violation, checked integer overflow, sıfıra integer bölme ve başarısız runtime contract panic üretir. Panic ilk profilde yakalanamaz; aktif stack boyunca cleanup yürütülür, ardından süreç başarısız exit status ile sonlanır. OOM veya OS tarafından zorla sonlandırma cleanup garantisi dışındadır. FFI sınırından panic geçmez; sınırda süreç sonlandırılır.
- **ERR-003 MUST:** `defer` blokları kaydedildikleri scope'tan normal çıkış, return, `?` veya panic ile ayrılırken LIFO ve tam bir kez yürütülür. Cleanup sırasında ikinci panic süreci sonlandırır; kalan cleanup garanti edilmez. `defer` içinden return, `?` ile dış scope'a çıkış veya await yasaktır. Kayıt anında referans alınan yerel binding scope sonuna kadar canlı tutulur.

Kabul: Err propagation, normal dönüş, nested defer, panic ve double-panic testleri; cleanup sırası ve exit status gözlenir. Örnek `divide` fonksiyonu sıfır böleni Err olarak ele alır; diğer arithmetic panic koşulları ayrıca ele alınmalıdır.

### 9.12. Execution ve modül sınırı

**EXE-001 MUST:** Interpreter ve AOT aynı lexical/type/error semantiğini kullanır; aynı deterministik girdi için aynı gözlenebilir çıktı, Result ve panic kategorisi üretilir. AI, saat, dış I/O ve scheduler sonuçları eşdeğerlik testinde mock veya sabit girdi ile kontrol edilir. Import ilk profilde proje köküne göre noktalı modül yolunu `.aipp` dosyasına çözer; `std` toolchain tarafından sağlanır. Döngüsel import ve aynı scope'ta çakışan isim hata üretir. `import std.ai` son segmenti `ai` olarak bağlar. Modül dışına ilk profilde yalnızca fonksiyon ve tip deklarasyonları açılır; global mutable state yoktur.

Kabul: aynı conformance corpus iki backend üzerinde çalışır; döngüsel import ve duplicate symbol reddedilir.

## **10. AI++ Intent-Based Programming**

AI++ dilinin en yenilikçi özelliklerinden biri olması hedeflenen programlama modelidir.

Geliştirici ne yapılması gerektiğini tanımlar. AI uygulanabilir kod üretir. Compiler ve doğrulama sistemi üretilen kodu kontrol eder.

### **10.1. Intent anahtar kelimesi**

```
intent fn calculateDiscount(
    price: Decimal,
    rate: Decimal
) -> Result[Decimal, Error] {

    description:
        """
        Calculate the discounted price.
        Reject negative prices.
        Discount rate must be between 0 and 1.
        Round to two decimal places.
        """
}
```

### **10.2. Intent compilation workflow**

```
aiplus generate

aiplus generate --review

aiplus generate --accept

aiplus build --locked --offline
```

AI tarafından üretilen kod her derleme sırasında yeniden oluşturulmamalıdır. Onaylanmış kod versiyon kontrolüne dahil edilmelidir.

Bu yöntem derleme maliyetini, model bağımlılığını ve beklenmeyen davranışları azaltır.

### 10.3. Normatif intent ve deterministik build (AIR-005/006/008/009, F-02)

- **INT-001 MUST:** `generate` aday kod üretir; `--review` diff ve doğrulama sonucunu gösterir; `--accept` yalnızca incelenen adayın hash'i değişmemişse onaylı kaynak ve intent manifestini yazar. Build hiçbir durumda AI çağrısı veya otomatik regeneration yapmaz.
- **INT-002 MUST:** Manifest intent kimliği, normalize intent ve contract hash'i, fonksiyon imzası, üretilen kaynak hash'i, toolchain sürümü ve bağımlılık lock hash'i içerir. Provider/model bilgisi mevcutsa provenance olarak saklanır; model sürümü bilinmiyorsa unknown kaydedilir. Hash bütünlük kontrolüdür, tek başına kimlik doğrulama değildir.
- **INT-003 MUST:** Eksik, eski, değiştirilmiş veya tip kontrolünden geçmeyen artifact ile build nonzero exit ve diagnostic verir. Onaylı kaynak versiyon kontrolüne girer; manuel düzenleme yeniden review/accept gerektirir. Offline build gerekli yerel bağımlılıklar mevcutsa AI olmadan çalışır; eksik bağımlılıkta ağ erişmeden hata verir.
- **INT-004 MUST:** Aynı kaynak, manifest, bağımlılık, hedef, compiler/linker sürümü ve build seçenekleriyle deterministik çıktı hedeflenir. Mutlak yollar ve timestamp normalize edilir; bit-identical binary NFR-009 testinde ölçülür. AI runtime çağrılarının sonuçları deterministik kabul edilmez.

Kabul: ağ kapalı ve provider kaldırılmış ortamda onaylı intent build başarılı; unresolved/stale intent build başarısız; ağ çağrısı sayısı sıfır; iki temiz eşdeğer build hash karşılaştırması. Intent özelliği MVP sonrası etkinleştirilse bile AI-free build kuralı MVP'de geçerlidir.

## **11. Contract-Based AI Programming**

AI tarafından oluşturulan fonksiyonların davranışları mümkün olduğunca matematiksel ve mantıksal kurallarla sınırlandırılmalıdır.

```
intent fn sortNumbers(
    numbers: List[Int]
) -> List[Int] {

    description:
        "Sort numbers in ascending order"

    ensure:
        result.length == numbers.length

    ensure:
        result.isSorted()

    ensure:
        result.isPermutationOf(numbers)

    effects:
        pure
}
```

| Anahtar kelime | Görev                                              |
| -------------- | -------------------------------------------------- |
| `require`      | Fonksiyon ön koşulu                                |
| `ensure`       | Fonksiyon son koşulu                               |
| `invariant`    | Korunması gereken koşul                            |
| `effects`      | İzin verilen yan etkiler                           |
| `pure`         | Yan etkisiz işlem                                  |
| `intent`       | AI tarafından gerçekleştirilecek kod üretim talebi |

Compiler yalnızca tanımlı ve sound statik analiz alt kümesinde ispat iddiasında bulunmalıdır; ispatlanamayan çalıştırılabilir contract runtime kontrolü olarak kalmalıdır.

AI tarafından üretilen her programın doğruluğunun otomatik olarak ispatlanabileceği varsayılmamalıdır.

### 11.1. Normatif contract sınırı (FR-036/037, F-27)

**CTR-001 MUST (contract profili etkin olduğunda):** require girişte, ensure başarılı normal dönüşte, invariant tanımlı public operasyon giriş/çıkışında değerlendirilir. Result döndüren fonksiyonda ensure tüm normal dönüşlerde Result değeri üzerinden değerlendirilir; panic çıkışında ensure çalışmaz. `result` yalnızca ensure bağlamında dönüş değeridir. Contract ifadeleri Bool, yan etkisiz ve sonlanabilir olmalıdır; ilk profil literal, parametre, alan okuma, checked aritmetik, karşılaştırma, boolean işlemler ve compiler tarafından güvenli kabul edilen sonlu koleksiyon predicate'leri ile sınırlıdır. AI, FFI, I/O, recursion ve keyfi kullanıcı çağrısı yasaktır.

**CTR-002 MUST:** Statik doğrulama ilk aşamada constant folding ve basit sabit aralık analizine sınırlıdır. Sonuç proven / disproven / unknown olarak raporlanır; disproven compile error, unknown runtime assertion. Debug ve release aynı contract davranışına sahiptir. Test geçmesi formal proof değildir. Contract ihlali ERR-002 panic üretir.

**CTR-003 MUST:** `pure` işaretli fonksiyonlar dış I/O, AI, global mutation, FFI ve doğrulanmamış impure çağrılar yapamaz. Compiler çağrı grafiğini kontrol eder; bilinmeyen effect reddedilir. Contract örneğindeki `isSorted` ve `isPermutationOf` ancak doğrulanmış sonlu predicate implementasyonlarıyla kullanılabilir.

Kabul: sabit false reddedilir; unknown runtime'da kontrol edilir; yanlış sonuç ensure ihlali üretir; pure fonksiyondaki AI/I/O çağrısı reddedilir. Genel program doğruluğu ispatı taahhüt edilmez.

## **12. Agent-Oriented Programming**

AI++ dilinde AI Agent geliştirme standartlaştırılmalıdır.

```
agent DocumentAnalyst {

    model: "local:default"

    goal:
        "Analyze documents and generate reports"

    tools: [
        readDocument,
        summarizeDocument,
        generateReport
    ]

    permissions {
        filesystem: read_only
        network: denied
        execute: denied
    }

    limits {
        maxIterations: 10
        timeout: 60s
        maxTokens: 8192
    }
}
```

Agent çalıştırma:

```
let analyst = DocumentAnalyst()

let report = await analyst.run(document)?
```

### **Agent gereksinimleri**

| ID      | Gereksinim                |
| ------- | ------------------------- |
| AGT-001 | Agent tanımlama           |
| AGT-002 | Goal management           |
| AGT-003 | Tool calling              |
| AGT-004 | Agent memory              |
| AGT-005 | Agent lifecycle           |
| AGT-006 | Permission management     |
| AGT-007 | Execution sandbox         |
| AGT-008 | Timeout                   |
| AGT-009 | Iteration limits          |
| AGT-010 | Cost limits               |
| AGT-011 | Human approval            |
| AGT-012 | Multi-agent communication |
| AGT-013 | Agent orchestration       |
| AGT-014 | Audit logging             |
| AGT-015 | Agent testing             |
| AGT-016 | Agent cancellation        |
| AGT-017 | Agent isolation           |
| AGT-018 | Structured output         |
| AGT-019 | Agent checkpoint          |
| AGT-020 | Agent recovery            |

## **13. AI-Friendly Language Design**

AI++ yalnızca AI kullanan değil, yapay zekânın kolaylıkla kod üretebildiği bir programlama dili olmalıdır.

Bu bölüm projenin ticari farklılaşması açısından özellikle önemlidir.

| ID      | Gereksinim                                      |
| ------- | ----------------------------------------------- |
| AIF-001 | Az sayıda syntax kuralı                         |
| AIF-002 | Tutarlı anahtar kelimeler                       |
| AIF-003 | Açık tip sistemi                                |
| AIF-004 | Standart proje yapısı                           |
| AIF-005 | Makine tarafından okunabilir gramer             |
| AIF-006 | JSON formatında AST                             |
| AIF-007 | JSON formatında compiler diagnostics            |
| AIF-008 | Makine tarafından okunabilir API dokümantasyonu |
| AIF-009 | Yapılandırılmış sembol tablosu                  |
| AIF-010 | Dependency graph API                            |
| AIF-011 | Type information API                            |
| AIF-012 | AI tarafından erişilebilir LSP                  |
| AIF-013 | Standart kod formatı                            |
| AIF-014 | AI context export                               |
| AIF-015 | AI kod doğrulama API                            |
| AIF-016 | AI refactoring API                              |
| AIF-017 | AI test execution API                           |
| AIF-018 | Semantik kod arama                              |
| AIF-019 | Project context indexing                        |
| AIF-020 | Token verimliliği                               |
| AIF-021 | AI eğitim veri seti                             |
| AIF-022 | Kod üretim benchmark veri seti                  |
| AIF-023 | Compiler tabanlı AI feedback loop               |
| AIF-024 | Güvenli otomatik kod düzeltme                   |
| AIF-025 | AI tarafından okunabilir dil spesifikasyonu     |

### **13.1. AI Developer Interface**

```
aiplus inspect --ast --json

aiplus inspect --types --json

aiplus inspect --symbols --json

aiplus inspect --dependencies --json

aiplus check --format json

aiplus context export

aiplus verify generated.aipp
```

Yapay zekâ bir AI++ projesini incelerken yalnızca kaynak kodu okuyarak tahmin yürütmemelidir. Compiler üzerinden kesin tip, sembol, bağımlılık ve hata bilgilerine ulaşabilmelidir.

### **13.2. AI Code Generation Feedback Loop**

AI kod üretir, compiler hataları bildirir, AI düzeltir ve doğrulama tekrarlanır. Döngü sınırlı sayıda çalıştırılır.

## **14. AI++ sistem mimarisi**

### **14.1. Temel mimari bileşenler**

| Bileşen                  | Görevi                        |
| ------------------------ | ----------------------------- |
| AI++ Compiler            | Deterministik derleme         |
| AI++ Runtime             | Program çalışma zamanı        |
| AI++ Intelligence Engine | AI işlemlerinin yönetimi      |
| AI++ Intent Engine       | Doğal dil tabanlı kod üretimi |
| AI++ Verification Engine | Kod ve AI çıktı doğrulaması   |
| AI++ Agent Engine        | Agent yönetimi                |
| AI++ Security Engine     | Güvenlik ve yetkilendirme     |
| AI++ Provider Engine     | Model sağlayıcı entegrasyonu  |
| AI++ Context Engine      | Proje bağlamı ve RAG          |
| AI++ Memory Engine       | Bellek yönetimi               |
| AI++ Package Engine      | Bağımlılık yönetimi           |
| AI++ Developer Tools     | Geliştirme araçları           |

## **15. Universal AI Provider Architecture**

AI++ belirli bir AI şirketine, modele veya API'ye bağımlı olmamalıdır.

### **15.1. Model değiştirme**

```
import std.ai

let model = ai.model("default")

let response = model.ask("Hello")?
```

Model ve sağlayıcı bilgileri kaynak kodu yerine proje yapılandırmasından yönetilmelidir.

`aiplus.toml`

```
[ai]
enabled = true
provider = "ollama"
model = "local-model"
offline = true

[ai.security]
allow_network = false
allow_code_upload = false
require_approval = true

[ai.limits]
max_tokens = 8192
timeout_seconds = 30
max_retries = 2
max_cost_usd = 0.0
```

### **15.2. AI Provider yetenekleri**

| Yetenek             | Destek hedefi |
| ------------------- | ------------- |
| Text generation     | Evet          |
| Code generation     | Evet          |
| Structured output   | Evet          |
| Tool calling        | Evet          |
| Streaming           | Evet          |
| Embeddings          | Evet          |
| Image understanding | Evet          |
| Audio processing    | İleri sürüm   |
| Model routing       | Evet          |
| Fallback provider   | Evet          |
| Local inference     | Evet          |
| Custom provider     | Evet          |
| Mock provider       | Evet          |

Her modelin bütün özellikleri desteklemesi beklenmemelidir. Provider katmanı model yeteneklerini algılamalı ve desteklenmeyen işlemleri açıkça reddetmelidir.

## **16. Standard Library Requirements**

### **16.1. Geleneksel standart kütüphaneler**

| Modül           | Görev                      |
| --------------- | -------------------------- |
| std.core        | Temel fonksiyonlar         |
| std.io          | Girdi ve çıktı             |
| std.fs          | Dosya sistemi              |
| std.os          | İşletim sistemi            |
| std.process     | Process yönetimi           |
| std.collections | Veri yapıları              |
| std.string      | Metin işleme               |
| std.math        | Matematik                  |
| std.decimal     | Finansal hesaplama         |
| std.time        | Tarih ve zaman             |
| std.regex       | Regular expressions        |
| std.crypto      | Kriptografi                |
| std.encoding    | Encoding                   |
| std.json        | JSON                       |
| std.csv         | CSV                        |
| std.net         | Ağ işlemleri               |
| std.http        | HTTP                       |
| std.sync        | Synchronization            |
| std.async       | Asenkron programlama       |
| std.log         | Logging                    |
| std.test        | Test                       |
| std.compress    | Sıkıştırma                 |
| std.ffi         | Diğer dillerle entegrasyon |
| std.security    | Güvenlik                   |

### **16.2. AI standart kütüphaneleri**

| Modül            | Görev                          |
| ---------------- | ------------------------------ |
| std.ai           | Temel AI API                   |
| std.ai.models    | Model yönetimi                 |
| std.ai.providers | Provider sistemi               |
| std.ai.prompt    | Prompt yönetimi                |
| std.ai.agent     | Agent geliştirme               |
| std.ai.tools     | Tool calling                   |
| std.ai.memory    | Agent memory                   |
| std.ai.context   | Context management             |
| std.ai.embedding | Embeddings                     |
| std.ai.vector    | Vector işlemleri               |
| std.ai.rag       | Retrieval-Augmented Generation |
| std.ai.vision    | Görüntü analizi                |
| std.ai.audio     | Ses işleme                     |
| std.ai.cache     | AI caching                     |
| std.ai.security  | AI güvenliği                   |
| std.ai.eval      | AI değerlendirme               |
| std.ai.test      | AI test ve mock                |
| std.ai.cost      | Maliyet yönetimi               |
| std.ai.mcp       | MCP entegrasyonu               |
| std.ai.workflow  | AI workflow                    |
| std.ai.guard     | AI çıktı kontrolleri           |

AI kütüphaneleri modüler olmalıdır. AI kullanmayan bir uygulamanın binary dosyasına LLM, inference engine veya AI runtime eklenmemelidir.

## **17. Bellek yönetimi**

AI++ için başlangıçta tek ve sade bir otomatik bellek yönetimi modeli geliştirilmelidir.

| Özellik                        | Gereksinim              |
| ------------------------------ | ----------------------- |
| Automatic memory management    | Zorunlu                 |
| Garbage collection             | İlk profil: tracing, non-moving, stop-the-world mark-sweep |
| Value types                    | Zorunlu                 |
| Escape analysis                | Hedef                   |
| Bounds checking                | Zorunlu                 |
| Null safety                    | Zorunlu                 |
| Deterministic resource cleanup | Zorunlu                 |
| Arena allocation               | İleri sürüm             |
| Explicit ownership             | İleri sürüm             |
| Unsafe pointers                | Kontrollü               |
| GPU memory                     | İleri sürüm             |
| AI model memory management     | Opsiyonel AI runtime    |

AI modellerinin RAM ve VRAM kullanımı klasik uygulama belleğinden ayrı yönetilmelidir.

AI++ ile yazılmış basit bir hesap makinesi, AI özelliklerinin varlığı nedeniyle yüzlerce megabayt RAM tüketmemelidir.

### 17.1. Normatif bellek ve kaynak modeli (FR-015/035/040, F-01/F-13/F-62)

- **MEM-001 MUST:** İlk runtime non-moving, stop-the-world tracing mark-sweep GC kullanır. Heap nesneleri erişilebilirlik üzerinden yaşar; root set aktif stack, global runtime roots ve kayıtlı FFI handles içerir. Compiler safepoint ve root metadata üretir; interpreter aynı root kurallarını uygular. Erişilebilir nesne toplanamaz; döngüsel erişilemez nesneler toplanabilir. GC zamanlaması gözlenebilir dil garantisi değildir; finalizer ile kaynak temizliği yasaktır.
- **MEM-002 MUST:** Scalar ve value struct kopyalama değer semantiğidir; List/Map gibi managed koleksiyonlar referans semantiğidir. Value struct içindeki managed referans kopyası aynı nesneyi gösterir. GC referansları safe kodda pointer arithmetic veya manuel free kabul etmez. Bounds ve null safety release build'de de korunur.
- **MEM-003 MUST:** Dosya/socket gibi harici kaynaklar explicit close ve `defer` ile yönetilir; close idempotent, kapalı handle kullanımı Result Err üretir. GC kaynak kapatma garantisi vermez. İlk profil resource handle alias'ları aynı kapalı durumunu paylaşır. `defer` semantiği ERR-003 ile tanımlıdır; scope çıkışı ve heap reclamation birbirinden bağımsızdır.
- **MEM-004 MUST:** AI model RAM/VRAM ve inference runtime ayrı modüldür; AI kullanılmayan program AI engine yüklemez. Escape analysis, moving GC, arena ve ownership optimizasyonları bu profilin garantisi değildir.

Kabul: root canlılığı, cyclic garbage, allocation stress, alias/close, early return ve panic cleanup testleri; GC test hook ile collection tetiklenir. NFR bellek ve latency hedefleri ölçülmeden sağlanmış kabul edilmez.

### 17.2. Güvenli alt küme ve ABI (FR-022/031, NFR-017, F-26)

- **SAFE-001 MUST:** Safe kod için use-after-free, double-free, out-of-bounds erişim ve geçersiz null dereference engellenir; garanti doğru compiler/runtime ve sözleşmeye uygun unsafe/FFI implementasyonuna bağlıdır. Unsafe veya yabancı kod hataları bu garantinin dışındadır; unsafe tüm kontrolleri otomatik kapatmaz.
- **ABI-001 MUST (FFI profili):** İlk hedef Linux x86_64 System V C ABI. Sabit genişlikli integer ve Float32/64, açık C layout wrapper ve opaque handle desteklenir. Managed String/List/enum/Result/generic doğrudan ABI'den geçmez. Struct C layout yalnızca açıkça tanımlanan FFI tiplerinde, platform alignment/padding kurallarına göre uygulanır. Variadic ve callback ilk FFI profilinde kapsam dışıdır.
- **ABI-002 MUST:** Yabancı pointer dereference ve FFI çağrısı unsafe sınırında yapılır. C'ye verilen managed nesne opaque kayıtlı handle ile root olarak tutulur; release handle root kaydını kaldırır. Harici allocation onu oluşturan allocator ile serbest bırakılır. Borrowed buffer yalnızca çağrı süresince geçerlidir; C tarafında saklanması yasaktır. FFI panic sınırı ERR-002'ye tabidir.

Kabul: C harness ile scalar/layout round-trip, handle lifetime ve release testleri; safe kodda raw pointer işlemi reddedilir. Unsafe hatalarının bütün etkilerini engelleme iddiası yoktur.

### 17.3. Concurrency güvenlik sınırı (FR-019–021, NFR-018, F-26)

**CON-001 MUST:** İlk MVP kullanıcı kodu tek thread üzerinde çalışır; AI provider worker'ları managed heap'e doğrudan erişemez, doğrulanmış veri kopyaları ile haberleşir. İleri concurrency profilinde thread'ler arası mutable managed nesne paylaşımı varsayılan yasaktır; mesajlar immutable değer kopyaları veya runtime tarafından senkronize edilen handle üzerinden taşınır. Safe API'ler data race oluşturamaz; deadlock ve mantıksal race freedom garantisi verilmez. Shared heap, async cancellation ve GC safepoint koordinasyonu ayrı concurrency spesifikasyonu ve PoC onaylanmadan etkinleştirilmez.

Kabul: MVP thread API reddi, provider worker isolation testi; ileri profil için race stress ve negatif paylaşım testleri release önkoşuludur.

## **18. Non-Functional Requirements**

### **18.1. Performans ve kaynak kullanımı**

| ID      | Gereksinim                   | Hedef                                  |
| ------- | ---------------------------- | -------------------------------------- |
| NFR-001 | Hello World derleme süresi   | 1 saniye altı                          |
| NFR-002 | Incremental build            | 500 ms altı                            |
| NFR-003 | CLI startup                  | 50 ms altı                             |
| NFR-004 | Minimal CLI RAM              | 20 MB altı                             |
| NFR-005 | Minimal binary               | 2 MB altı                              |
| NFR-006 | Sayısal işlem performansı    | Seçili C benchmark hızının en az %80'i |
| NFR-007 | AI olmayan uygulama overhead | AI kaynaklı zorunlu overhead olmamalı  |
| NFR-008 | Compiler test coverage       | %85 hedef                              |
| NFR-009 | Reproducible build           | Zorunlu                                |
| NFR-010 | Offline compilation          | Zorunlu                                |
| NFR-011 | AI lazy loading              | Zorunlu                                |
| NFR-012 | Model unloading              | Desteklenmeli                          |
| NFR-013 | CPU / RAM / VRAM limits      | Yapılandırılabilir                     |
| NFR-014 | Streaming AI output          | Desteklenmeli                          |
| NFR-015 | AI caching                   | Yapılandırılabilir                     |
| NFR-016 | Concurrent AI requests       | Sınırlandırılabilir                    |

Bunlar ölçülmüş değerler değil, mühendislik hedefleridir. Özellikle GC, binary boyutu ve LLVM derleme süreleri arasında yapılacak optimizasyonlar prototip aşamasında doğrulanmalıdır.

### **18.2. Güvenlik ve güvenilirlik**

| ID      | Gereksinim                         |
| ------- | ---------------------------------- |
| NFR-017 | Safe subset memory safety (§17.2 SAFE-001) |
| NFR-018 | Safe concurrency sınırı (§17.3 CON-001) |
| NFR-019 | Compiler crash resistance          |
| NFR-020 | Dependency integrity               |
| NFR-021 | Package signing                    |
| NFR-022 | SBOM generation                    |
| NFR-023 | Secure defaults                    |
| NFR-024 | Backward compatibility             |
| NFR-025 | LTS desteği                        |
| NFR-026 | Telemetri varsayılan olarak kapalı |
| NFR-027 | Platform bağımsızlık               |
| NFR-028 | x86_64 ve ARM64 desteği            |
| NFR-029 | Erişilebilirlik                    |
| NFR-030 | Çok dilli dokümantasyon            |

## **19. AI++ Security Model**

AI işlemleri varsayılan olarak güvenilmeyen işlemler şeklinde değerlendirilmelidir.

**Zero Trust AI Architecture**

**AI Input Validation**

Prompt ve dış veri kontrolü

**Permission Control**

Dosya, ağ, process ve araç yetkileri

**Sandbox Execution**

İzole çalışma ortamı

**Resource Limits**

CPU, RAM, token, süre ve maliyet sınırları

**Output Validation**

Tip, şema ve içerik doğrulaması

**Human Approval**

Kritik işlemlerde insan onayı

**Audit Trail**

İşlem geçmişi ve izlenebilirlik

### **19.1. Security Requirements**

| ID      | Gereksinim                        |
| ------- | --------------------------------- |
| SEC-001 | Default deny permissions          |
| SEC-002 | AI filesystem isolation           |
| SEC-003 | AI network isolation              |
| SEC-004 | Process execution control         |
| SEC-005 | Prompt injection risk mitigation  |
| SEC-006 | Secret management                 |
| SEC-007 | Sensitive data masking            |
| SEC-008 | API key protection                |
| SEC-009 | Model access control              |
| SEC-010 | AI sandbox                        |
| SEC-011 | Human approval                    |
| SEC-012 | AI output validation              |
| SEC-013 | Package signature verification    |
| SEC-014 | Dependency vulnerability scanning |
| SEC-015 | Audit logging                     |
| SEC-016 | Rate limiting                     |
| SEC-017 | Cost limiting                     |
| SEC-018 | Model provenance                  |
| SEC-019 | Generated code provenance         |
| SEC-020 | Secure offline operation          |
| SEC-021 | Least privilege                   |
| SEC-022 | Supply-chain security             |
| SEC-023 | Cache isolation                   |
| SEC-024 | Secure tool calling               |
| SEC-025 | AI policy enforcement             |

Özellikle AI tarafından üretilen shell komutları, dosya silme işlemleri, finansal işlemler ve dış sistemlere veri gönderme işlemleri açık yetkilendirme olmadan gerçekleştirilememelidir.

## **20. Developer Experience Requirements**

AI++ geliştiricinin ihtiyaç duyduğu araçları tek bir CLI üzerinden sunmalıdır.

| ID     | Gereksinim                                |
| ------ | ----------------------------------------- |
| UX-001 | Tek komutla kurulum                       |
| UX-002 | Tek komutla proje oluşturma               |
| UX-003 | Minimal yapılandırma                      |
| UX-004 | Açıklayıcı compiler mesajları             |
| UX-005 | Otomatik düzeltme önerileri               |
| UX-006 | AI destekli hata açıklamaları             |
| UX-007 | IDE autocomplete                          |
| UX-008 | Syntax highlighting                       |
| UX-009 | Offline geliştirme                        |
| UX-010 | Browser playground                        |
| UX-011 | Resmi eğitim dokümanları                  |
| UX-012 | Otomatik formatter                        |
| UX-013 | Erişilebilirlik                           |
| UX-014 | Özelleştirilebilir kısayollar             |
| UX-015 | Mouse ağırlıklı kullanım desteği          |
| UX-016 | Çok dilli hata mesajları                  |
| UX-017 | AI destekli refactoring                   |
| UX-018 | AI destekli test üretimi                  |
| UX-019 | AI destekli kod inceleme                  |
| UX-020 | AI kullanım maliyetlerinin görüntülenmesi |

### **20.1. Akıllı compiler hata mesajı**

**AI++ Compiler — Error E0102**

src/main.aipp:3:15

```
let age = "25"

let result = age + 10
```

String ve Int tipleri doğrudan toplanamaz.

**Compiler önerisi**

```
let age = 25
let result = age + 10
```

**Opsiyonel AI açıklaması**

Bu değişken kullanıcıdan metin olarak geliyorsa, tipini değiştirmek yerine güvenli bir `Int.parse()` işlemi uygulayabilirsiniz.

Temel hata mesajı AI olmadan üretilmelidir. AI açıklaması isteğe bağlı olarak eklenmelidir.

## **21. AI++ Unified CLI**

```
# Proje yönetimi
aiplus new myproject
aiplus init
aiplus run
aiplus build
aiplus build --release
aiplus build --offline

# Kod kalitesi
aiplus check
aiplus test
aiplus fmt
aiplus lint
aiplus audit
aiplus doc

# Paket yönetimi
aiplus add postgres
aiplus remove postgres
aiplus update
aiplus publish

# Yapay zekâ
aiplus ai setup
aiplus ai models
aiplus ai status
aiplus ai usage
aiplus ai benchmark

# AI destekli geliştirme
aiplus explain
aiplus generate
aiplus optimize
aiplus review
aiplus fix --preview
aiplus fix --apply

# Intent programlama
aiplus generate --review
aiplus verify
aiplus build --locked

# AI-Friendly interface
aiplus inspect --ast --json
aiplus inspect --types --json
aiplus context export

# Agent
aiplus agent run
aiplus agent test

# Interactive
aiplus repl
```

## **22. Teknoloji seçimleri**

| Bileşen                     | Önerilen teknoloji         |
| --------------------------- | -------------------------- |
| Compiler Language           | Rust                       |
| Compiler Backend            | LLVM                       |
| Lexer                       | Handwritten Lexer          |
| Parser                      | Recursive Descent + Pratt  |
| AST                         | Rust Structures            |
| Intermediate Representation | HIR / MIR                  |
| Runtime                     | Rust                       |
| Interpreter                 | Rust                       |
| AI Engine                   | Rust                       |
| Async Runtime               | Tokio                      |
| HTTP Client                 | Reqwest                    |
| Local LLM                   | Ollama / llama.cpp         |
| Local Inference             | Candle / ONNX Runtime      |
| AI Sandbox                  | Wasmtime + OS isolation    |
| AI Cache                    | SQLite                     |
| AI Protocol                 | MCP                        |
| Structured Output           | JSON Schema                |
| Package Configuration       | TOML                       |
| Package Registry            | Rust veya Go               |
| Registry Database           | PostgreSQL                 |
| Package Storage             | S3 compatible              |
| IDE Integration             | LSP                        |
| Debugger                    | LLDB / DWARF               |
| Documentation               | Markdown / mdBook          |
| Fuzz Testing                | cargo-fuzz                 |
| Benchmark                   | Criterion / Hyperfine      |
| CI/CD                       | GitLab CI / GitHub Actions |
| License                     | Apache 2.0                 |

### **Neden Rust + LLVM?**

Rust compiler ve runtime geliştirmek için güçlü bir güvenlik temeli sunarken LLVM çok sayıda işlemci mimarisine native kod üretme imkânı sağlar.

Uzun vadede AI++ kendi compiler'ını derleyebilen bir **self-hosted programming language** haline getirilebilir.

## **23. Proje dizin yapısı**

```
aiplus/
│
├── compiler/
│   ├── lexer/
│   ├── parser/
│   ├── ast/
│   ├── semantic/
│   ├── typechecker/
│   ├── effects/
│   ├── hir/
│   ├── mir/
│   ├── optimizer/
│   ├── codegen/
│   └── diagnostics/
│
├── runtime/
│   ├── memory/
│   ├── gc/
│   ├── scheduler/
│   ├── concurrency/
│   └── platform/
│
├── ai/
│   ├── engine/
│   ├── providers/
│   ├── models/
│   ├── intent/
│   ├── agents/
│   ├── prompts/
│   ├── context/
│   ├── embeddings/
│   ├── rag/
│   ├── tools/
│   ├── mcp/
│   ├── cache/
│   ├── evaluation/
│   └── cost/
│
├── verification/
│   ├── contracts/
│   ├── static-analysis/
│   ├── generated-code/
│   └── validation/
│
├── security/
│   ├── sandbox/
│   ├── permissions/
│   ├── policies/
│   ├── secrets/
│   └── audit/
│
├── stdlib/
│   ├── core/
│   ├── collections/
│   ├── io/
│   ├── fs/
│   ├── net/
│   ├── http/
│   ├── crypto/
│   └── ai/
│
├── tools/
│   ├── cli/
│   ├── formatter/
│   ├── linter/
│   ├── package-manager/
│   ├── language-server/
│   ├── debugger/
│   └── doc-generator/
│
├── registry/
├── playground/
├── editors/
├── examples/
├── benchmarks/
├── documentation/
│
├── specification/
│   ├── SRS.md
│   ├── LANGUAGE.md
│   ├── GRAMMAR.ebnf
│   ├── TYPE_SYSTEM.md
│   ├── MEMORY_MODEL.md
│   ├── AI_ARCHITECTURE.md
│   ├── AI_PROVIDER_API.md
│   ├── INTENT_MODEL.md
│   ├── AGENT_MODEL.md
│   ├── CONTRACT_MODEL.md
│   ├── SECURITY.md
│   └── ROADMAP.md
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── compiler/
│   ├── conformance/
│   ├── ai/
│   ├── security/
│   └── fuzz/
│
├── scripts/
├── Cargo.toml
├── LICENSE
└── README.md
```

## **24. Ticari strateji**

AI++ projesinin ticari olarak başarılı olması için yalnızca teknik özellikleri değil, geliştiricilere sağladığı ekonomik fayda da önemlidir.

### **24.1. Hedef müşteri segmentleri**

| Segment                 | AI++ değer önerisi                       | Öncelik |
| ----------------------- | ---------------------------------------- | ------- |
| Yazılım şirketleri      | AI destekli üretkenlik                   | Kritik  |
| Savunma sanayisi        | Offline AI ve veri güvenliği             | Kritik  |
| Kamu kurumları          | Lokal AI ve bağımsız altyapı             | Yüksek  |
| Bankacılık              | Deterministik ve denetlenebilir işlemler | Yüksek  |
| AI girişimleri          | Hızlı Agent geliştirme                   | Kritik  |
| Cloud şirketleri        | Düşük kaynak tüketimi                    | Yüksek  |
| Eğitim kurumları        | Hızlı öğrenme                            | Yüksek  |
| Endüstriyel otomasyon   | Native ve Edge AI                        | Orta    |
| Veri analizi şirketleri | AI ve yüksek performans                  | Yüksek  |
| Bireysel geliştiriciler | Kolaylık ve üretkenlik                   | Kritik  |

### **24.2. Ticari ürün ailesi**

**AI++ Core**

Açık kaynak programlama dili

**AI++ Compiler**

Native compiler ve doğrulama

**AI++ Intelligence**

Universal AI Engine

**AI++ Agent**

Agent geliştirme platformu

**AI++ Studio**

AI destekli IDE

**AI++ Enterprise**

Kurumsal ve offline geliştirme

**AI++ Secure**

Güvenlik ve kod denetimi

**AI++ Cloud**

Cloud build ve AI servisleri

**AI++ Registry**

Paket ve Agent deposu

**AI++ Edge**

Lokal ve gömülü AI

**AI++ Academy**

Eğitim ve sertifikasyon

**AI++ Hub**

Geliştirici ekosistemi

### **24.3. Gelir modeli**

| Ürün                  | Gelir modeli         |
| --------------------- | -------------------- |
| AI++ Core             | Ücretsiz açık kaynak |
| AI++ Compiler         | Ücretsiz açık kaynak |
| AI++ Standard Library | Ücretsiz açık kaynak |
| AI++ Enterprise       | Kurumsal abonelik    |
| AI++ LTS              | Uzun süreli destek   |
| AI++ Studio Pro       | Abonelik             |
| AI++ Secure           | Kurumsal lisans      |
| AI++ Private Registry | Abonelik             |
| AI++ Cloud            | Kullanım bazlı       |
| AI++ Agent Hosting    | Kullanım bazlı       |
| AI++ Academy          | Eğitim               |
| AI++ Certification    | Sertifikasyon        |
| AI++ Consulting       | Danışmanlık          |

### **24.4. İlk pazara giriş stratejisi**

AI++ ilk aşamada üç alana odaklanmalıdır:

**1. AI uygulamaları ve Agent geliştirme**

Python tabanlı büyük framework'lere alternatif olabilecek sade, güvenli ve model bağımsız bir geliştirme ortamı.

**2. CLI, otomasyon ve backend**

Python'un öğrenme kolaylığı ile native binary dağıtımını birleştirmeyi hedefleyen uygulamalar.

**3. Offline kurumsal AI**

Kaynak kodunu veya kurumsal verilerini bulut servislerine gönderemeyen şirketler için lokal AI destekli geliştirme ortamı.

Bu üç alan AI++ projesinin ilk ticari kullanım senaryoları olmalıdır.

## **25. Test ve doğrulama gereksinimleri**

| Test kategorisi        | Amaç                            |
| ---------------------- | ------------------------------- |
| Unit Tests             | Bileşen doğrulama               |
| Integration Tests      | Bileşenlerin birlikte çalışması |
| Compiler Tests         | Derleme doğruluğu               |
| Conformance Tests      | Dil spesifikasyonuna uyumluluk  |
| Regression Tests       | Geriye dönük hata kontrolü      |
| Fuzz Tests             | Beklenmeyen girdiler            |
| Memory Tests           | Bellek güvenliği                |
| Security Tests         | Güvenlik açıkları               |
| Performance Tests      | CPU ve RAM ölçümleri            |
| Cross-platform Tests   | Platform uyumluluğu             |
| AI Provider Tests      | Model entegrasyonları           |
| AI Mock Tests          | Tekrarlanabilir AI testleri     |
| Intent Tests           | Üretilen kodun doğrulanması     |
| Agent Tests            | Agent davranışı                 |
| Prompt Injection Tests | AI güvenlik riskleri            |
| Permission Tests       | Yetkilendirme                   |
| Cost Limit Tests       | AI maliyet sınırları            |
| Reproducibility Tests  | Tekrarlanabilir derleme         |
| AI Evaluation Tests    | Model çıktı kalitesi            |
| Human Usability Tests  | Öğrenme kolaylığı               |

### **25.1. AI++ başarı göstergeleri**

| KPI                        | İlk hedef                             |
| -------------------------- | ------------------------------------- |
| Hello World öğrenme süresi | 5 dakika                              |
| İlk CLI uygulaması         | 1 saat                                |
| İlk AI uygulaması          | 30 dakika                             |
| İlk REST API               | 1 gün                                 |
| AI model değiştirme        | Kaynak kod değişikliği gerektirmemeli |
| Offline build başarısı     | Desteklenen projelerde %100           |
| Compiler conformance       | Zorunlu testlerde %100                |
| AI kod üretim başarısı     | Tanımlanacak benchmark ile ölçüm      |
| AI maliyet kontrolü        | Yapılandırılmış limitlere uyum        |
| Güvenlik politikaları      | Yetkisiz işlemlerin engellenmesi      |

## **26. Geliştirme yol haritası**

## **AI++ Development Roadmap**

36 aylık önerilen geliştirme planı

Language Specification

Ay 1–2

Lexer / Parser / AST

Ay 3–5

Type System / Interpreter

Ay 4–7

Native Compiler / LLVM

Ay 6–11

Runtime / Memory / Stdlib

Ay 7–13

AI Provider Foundation

Ay 6–10

AI Compiler Integration

Ay 10–15

Intent / Contracts

Ay 13–19

Agent Engine / Security

Ay 15–21

CLI / Package Manager

Ay 10–16

LSP / Developer Tools

Ay 13–19

Beta / Security / QA

Ay 20–24

Stable Release 1.0

Ay 25–27

Commercial Ecosystem

Ay 25–36

Universal Expansion

Ay 28–36

061218243036

| Versiyon | İçerik                            |
| -------- | --------------------------------- |
| v0.0.1   | Dil grameri                       |
| v0.0.2   | Lexer                             |
| v0.0.3   | Parser ve AST                     |
| v0.0.4   | Interpreter                       |
| v0.1.0   | Minimum çalışan dil               |
| v0.2.0   | Native compiler                   |
| v0.3.0   | AI Provider Foundation            |
| v0.4.0   | AI Compiler Integration           |
| v0.5.0   | Intent-Based Programming          |
| v0.6.0   | Contract ve Verification          |
| v0.7.0   | Agent Programming                 |
| v0.8.0   | Developer Ecosystem               |
| v0.9.0   | Enterprise Beta                   |
| v1.0.0   | Stable AI-Native Language         |
| v1.5.0   | Enterprise / Cloud                |
| v2.0.0   | Web / Mobile / Desktop            |
| v3.0.0   | Embedded / GPU / Advanced Systems |

Takvim finansman, ekip büyüklüğü ve teknik prototip sonuçlarına bağlı olarak güncellenmelidir.

## **27. MVP — Minimum Viable Product**

AI++ projesinin ilk sürümünde yapay zekâ entegrasyonu bulunmalı, ancak kapsam kontrol altında tutulmalıdır.

## **AI++ MVP Checklist**

**0/33**

Tamamlanma: %0

**Language Core**

EBNF dil grameri

Lexer / Tokenizer

Parser / AST

Temel veri tipleri

Statik tip kontrolü

Type inference

Fonksiyonlar ve değişkenler

Koşullar ve döngüler

Struct ve enum

Optional ve Result

Modül sistemi

Bellek yönetimi

**Compiler & Runtime**

Interpreter

LLVM native compilation

Linux x86_64 desteği

Compiler diagnostics

Temel standart kütüphane

**AI Foundation**

std.ai temel API

Universal provider interface

Ollama entegrasyonu

Bir cloud provider entegrasyonu

Structured AI output

AI mock provider

AI hata yönetimi

AI olmadan derleme

AI timeout ve maliyet sınırları

AI güvenlik politikaları

**Developer Tools**

Unified CLI

Formatter

Test framework

JSON compiler diagnostics

AI hata açıklaması

Örnek projeler ve dokümantasyon

&#x20;MVP kontrol listesini kopyala

### **27.1. MVP dışında tutulacak özellikler**

İlk prototipte mobil uygulama geliştirme, GUI framework, GPU programlama, özel IDE, multi-agent orchestration, ileri seviye ownership ve self-hosting bulunmamalıdır.

Intent-based programming ve Agent syntax için ilk aşamada teknik prototip hazırlanabilir; ancak bunların production seviyesinde tamamlanması MVP için zorunlu tutulmamalıdır.

## **28. Proje risk analizi**

| Risk                                  | Olasılık | Etki   | Önlem                         |
| ------------------------------------- | -------- | ------ | ----------------------------- |
| Dilin karmaşıklaşması                 | Yüksek   | Kritik | Minimal language core         |
| AI özelliklerinin dili ağırlaştırması | Yüksek   | Kritik | Modüler AI runtime            |
| AI hallucination                      | Yüksek   | Kritik | Doğrulama ve insan onayı      |
| Deterministik olmayan derleme         | Yüksek   | Kritik | Generated source lock         |
| Model sağlayıcı bağımlılığı           | Orta     | Yüksek | Provider abstraction          |
| Kaynak kodu sızıntısı                 | Orta     | Kritik | Offline ve permission sistemi |
| Prompt injection                      | Yüksek   | Kritik | Sandbox ve yetki sınırları    |
| AI maliyetlerinin artması             | Yüksek   | Yüksek | Token ve bütçe limitleri      |
| Performans hedeflerinin tutmaması     | Orta     | Yüksek | Benchmark                     |
| Bellek yönetimi karmaşıklığı          | Yüksek   | Kritik | Tek başlangıç modeli          |
| Kütüphane eksikliği                   | Yüksek   | Kritik | C ve Python FFI               |
| Kullanıcı kazanamama                  | Yüksek   | Kritik | Belirli hedef pazar           |
| Finansman eksikliği                   | Yüksek   | Kritik | Aşamalı geliştirme            |
| Marka adı çakışması                   | Belirsiz | Yüksek | Marka araştırması             |
| Güvenlik açıkları                     | Orta     | Kritik | Fuzzing ve security tests     |
| Çok fazla platforma odaklanma         | Yüksek   | Kritik | Aşamalı platform desteği      |

## **29. Tahmini geliştirme bütçesi**

## **AI++ proje maliyet hesaplayıcı**

Geliştirici sayısı

Kişi başı aylık maliyet ($)

Aylık AI ve model maliyeti ($)

Geliştirme süresi

**24 ay**

3

12

24

36

48

Ek altyapı giderleri

**%20**

Tahmini toplam maliyet

# **$588,000**

Personel

$480,000

AI servisleri

$12,000

Altyapı ve ek giderler

$96,000

Varsayımsal bütçe modelidir. Gerçek piyasa maliyeti veya yatırım teklifi değildir.

## **30. Hazırlanması gereken teknik dokümanlar**

SRS dokümanı onaylandıktan sonra aşağıdaki teknik dokümanlar hazırlanmalıdır.

| Sıra | Doküman                      | İçerik                            |
| ---- | ---------------------------- | --------------------------------- |
| 1    | SRS.md                       | Genel proje gereksinimleri        |
| 2    | LANGUAGE_SPECIFICATION.md    | Dilin kesin çalışma kuralları     |
| 3    | GRAMMAR.ebnf                 | Formal dil grameri                |
| 4    | TYPE_SYSTEM.md               | Tip sistemi                       |
| 5    | MEMORY_MODEL.md              | Bellek yönetimi                   |
| 6    | EFFECT_SYSTEM.md             | Yan etki kontrolü                 |
| 7    | COMPILER_ARCHITECTURE.md     | Compiler mimarisi                 |
| 8    | RUNTIME_SPECIFICATION.md     | Runtime                           |
| 9    | AI_ARCHITECTURE.md           | AI sistem mimarisi                |
| 10   | AI_PROVIDER_API.md           | Universal AI API                  |
| 11   | AI_FRIENDLY_SPECIFICATION.md | AI kod üretimine uygunluk         |
| 12   | INTENT_SPECIFICATION.md      | Intent-based programming          |
| 13   | CONTRACT_SPECIFICATION.md    | Contract programming              |
| 14   | AGENT_SPECIFICATION.md       | Agent programming                 |
| 15   | SECURITY_MODEL.md            | Güvenlik                          |
| 16   | STANDARD_LIBRARY.md          | Standart kütüphane                |
| 17   | PACKAGE_MANAGER.md           | Paket yönetimi                    |
| 18   | CLI_SPECIFICATION.md         | CLI komutları                     |
| 19   | TEST_SPECIFICATION.md        | Test ve kabul kriterleri          |
| 20   | BENCHMARK_SPECIFICATION.md   | Performans ölçümü                 |
| 21   | DEVELOPMENT_PLAN.md          | Sprint ve geliştirme planı        |
| 22   | COMMERCIAL_STRATEGY.md       | Ticari strateji                   |
| 23   | GOVERNANCE.md                | Dil yönetimi ve RFC süreci        |
| 24   | AI_EVALUATION.md             | AI çıktı kalitesi ve güvenilirlik |

## **31. AI++ önerilen baseline tasarım kararları**

| Karar                  | Seçim                              |
| ---------------------- | ---------------------------------- |
| Proje adı              | **AI++**                           |
| Teknik adı             | **aiplus**                         |
| Dosya uzantısı         | **.aipp**                          |
| Compiler dili          | **Rust**                           |
| Compiler backend       | **LLVM**                           |
| Programlama kategorisi | **Universal AI-Native**            |
| Programlama modeli     | **Hybrid Intelligence**            |
| Tip sistemi            | **Strong Static Typing**           |
| Bellek modeli          | **Tracing GC + deterministic defer** |
| Execution              | **Native AOT + Interpreter**       |
| AI mimarisi            | **Provider Independent**           |
| AI kullanımı           | **Optional**                       |
| AI kod üretimi         | **Verified & Versioned**           |
| AI çalışma ortamı      | **Local + Cloud**                  |
| Intent programming     | **YES**                            |
| Agent programming      | **YES**                            |
| Contract programming   | **YES**                            |
| Offline development    | **YES**                            |
| Memory safety          | **Safe subset; §17.2**             |
| Null safety            | **YES**                            |
| AI security            | **Zero Trust**                     |
| Package manager        | **Built-in**                       |
| Configuration          | **TOML**                           |
| Lisans                 | **Apache 2.0**                     |
| İlk platform           | **Linux x86_64**                   |
| İlk pazar              | **AI, CLI, Automation, Backend**   |
| Uzun vadeli hedef      | **Self-hosted Universal Language** |

## **32. AI++ projesinin benzersiz değer önerisi**

AI++ projesinin rekabet avantajı yalnızca yapay zekâ entegrasyonu olmamalıdır. Diğer diller de yapay zekâ entegrasyonu sağlayabilmektedir.

Asıl farklılaşma aşağıdaki altı özelliğin tek bir ekosistemde birleştirilmesi olmalıdır.

# **01**

**Human-Friendly**\
Python benzeri öğrenme kolaylığı ve sade kod yapısı.

# **02**

**AI-Friendly**\
Yapay zekânın daha az hatayla kod üretebilmesini sağlayan formal ve tutarlı dil yapısı.

# **03**

**AI-Native**\
Yerleşik model, Agent, Intent, RAG ve AI araçları.

# **04**

**High Performance**\
Native makine kodu ve düşük kaynak tüketimi hedefi.

# **05**

**Secure & Verifiable**\
AI çıktılarının doğrulanması, yetki kontrolü ve deterministik compiler.

# **06**

**Universal & Independent**\
Platformdan, AI modelinden ve servis sağlayıcısından bağımsız geliştirme.

## **33. Sonuç**

AI++ SRS dokümanı **v0.3.0** seviyesinde kritik bulgu düzeltmeleriyle güncellenmiştir.

Yeni tasarımda üç temel hedef bulunuyor:

- İnsanların kolaylıkla programlama yapabilmesi.
- Yapay zekânın güvenli ve doğrulanabilir şekilde programlama yapabilmesi.
- İnsan ve yapay zekânın aynı yazılım geliştirme ekosisteminde birlikte çalışabilmesi.

AI++ adı kullanıcı tarafından belirlenmiştir. `.aipp` dosya uzantısı, `aiplus` CLI adı, Rust, LLVM, bellek modeli, lisans ve ticari strateji ise onayına sunulan önerilerdir. Marka tescili ve isim uygunluğu henüz araştırılmamıştır. Kod örnekleri konsept tasarımlardır.

**Bir sonraki aşama: önerilen baseline kararlarının onayı, grammar/type/runtime prototipi ve bağımsız Quality Gate doğrulaması.** Bu aşamada dilin syntax yapısını, anahtar kelimelerini, operatörlerini, veri tiplerini, AI komutlarını ve formal gramerini kesinleştirerek doğrudan compiler geliştirmeye başlayabileceğimiz teknik temeli oluşturmalıyız.

## 34. Kritik bulgu kapanış matrisi ve release gate

Durum `RESOLVED-IN-DRAFT`: doküman düzeyinde çözüm önerildi; bağımsız review, ürün sahibi onayı ve test kanıtı henüz yoktur. Test ID'leri planlanan kanıtlardır, çalıştırılmış test değildir.

| Bulgu | Karar / normatif ID | Doğrulama kanıtı | Durum |
|---|---|---|---|
| F-01 | MEM-003, ERR-003 | CT-MEM-01 cleanup LIFO/alias | RESOLVED-IN-DRAFT |
| F-02 | INT-001–004 | CT-INT-01 offline/stale/reproducible | RESOLVED-IN-DRAFT |
| F-11 | SYN-001–003 | CT-SYN-01 lexer/parser golden | RESOLVED-IN-DRAFT |
| F-12 | TYP-001–006 | CT-TYP-01 positive/negative | RESOLVED-IN-DRAFT |
| F-13 | MEM-001–004 | CT-MEM-02 root/cycle/stress | RESOLVED-IN-DRAFT |
| F-14 | ERR-001–003 | CT-ERR-01 propagation/panic | RESOLVED-IN-DRAFT |
| F-26 | SAFE-001, ABI-001–002, CON-001 | CT-SAFE-01 C harness/race boundary | RESOLVED-IN-DRAFT |
| F-27 | CTR-001–003 | CT-CTR-01 proven/unknown/failure | RESOLVED-IN-DRAFT |
| F-62 | MEM-001, MEM-004 | POC-GC-01 latency/RSS/size | RESOLVED-IN-DRAFT |
| F-63 | TYP-001–003 | POC-TYP-01 specialization/IR | RESOLVED-IN-DRAFT |

### 34.1. Release kapsamı ve karar kayıtları

- v0.1.0: çekirdek interpreter prototipi; v0.2.0: native compiler; v0.3.0: AI foundation. Bunlar ürün sürümleridir, SRS v0.4.0 ile karıştırılmamalıdır. §27 MVP, bu üç kilometre taşını kapsayan teslimat profilidir; ilk interpreter prototipi ile eş anlamlı değildir.
- Intent/contract/agent ileri profilleri §26 roadmap sırasıyla etkinleştirilir. FFI, concurrency, interface, lambda, tam pattern matching ve diğer genişletmeler kendi normatif syntax/semantics ve conformance testleri onaylanmadan production desteği sayılmaz. Bu erteleme mevcut ürün MUST önceliklerini silmez; release allocation ürün sahibi onayı bekler.
- ADR-001: non-moving tracing GC; alternatifler ARC/ownership. Gerekçe: öğrenme kolaylığı ve döngüsel nesne desteği. Risk: pause ve RAM; POC-GC-01 zorunlu.
- ADR-002: nominal static types + local inference + monomorphization; alternatif type erasure. Risk: binary büyümesi ve compile time; POC-TYP-01 zorunlu.
- ADR-003: Result + noncatchable panic + defer; alternatif exception. Risk: unwinding/FFI; CT-ERR-01 zorunlu.
- ADR-004: AI generation ayrı, locked build deterministik; risk: stale artifact ve provenance; CT-INT-01 zorunlu.
- ADR-005: safe subset + explicit unsafe FFI; risk: foreign code ve ABI; CT-SAFE-01 zorunlu.
- ADR-006: sınırlı statik contract analizi + runtime assertions; risk: yanlış ispat ve runtime overhead; CT-CTR-01 zorunlu.
- Tüm ADR durumları Proposed; onaylayan: bekleniyor. v0.3.0 tarihinde kalan 60 bulgunun 29 yüksek seviyelisi §35–40 kapsamında ele alınmıştır; 31 orta/düşük bulgu sonraki revizyona bırakılmıştır. Bu sürüm otomatik Quality Gate PASS anlamına gelmez.


## 35. v0.4.0 normatif ek profil — kapsam ve dil semantiği

Bu bölüm ve §36–40 eski genel tabloların açıklaması ve gerektiğinde öncelikli normatif düzeltmesidir. Ürün MUST öncelikleri korunur; release ataması ayrı bir boyuttur. Tüm yeni kararlar Proposed durumundadır. Test kimlikleri planlanan doğrulama kanıtıdır; hiçbir test çalıştırılmış sayılmaz.

### 35.1. Release profilleri

- R1 = ürün v0.1: interpreter, SYN/TYP/ERR/EXE/MEM çekirdeği; Linux x86_64. R2 = v0.2: AOT ve aynı conformance corpus. R3 = v0.3: MVP teslimi; AI foundation, CLI, formatter, test runner, JSON diagnostics, örnekler. R4 = v0.4: AI compiler integration. R5 = v0.5 intent; R6 = v0.6 contracts; R7 = v0.7 agent; R8 = v0.8 ecosystem; R9 = v0.9 beta; R10 = v1.0 stable. POST = v1 sonrası.
- **REL-001 MUST:** MVP yalnızca R1–R3 profillerini kapsar. R3 AI hata açıklaması, temel diagnostic kodunu ve kaynak aralığını değiştirmeyen, isteğe bağlı AI çağrısıdır; R4 gelişmiş fix/test üretimidir. Ürün MUST olan ancak ileri profile atanan özellikler ilgili release öncesinde tamamlanmalıdır. Intent, agent, GUI, mobil, GPU, self-hosting MVP dışıdır. Universal platform desteği vizyondur, mevcut garanti değildir.
- **REL-002 MUST:** Her release, §43 tekil RTM ve ilgili normatif profil sözleşmelerindeki zorunlu requirement'ları ve bağlı testleri geçmeden yayımlanamaz. Desteklenmeyen özellikler sessizce yok sayılmaz. Kapsam değişikliği ürün sahibi onayı, etki analizi ve güncellenmiş test eşlemesi gerektirir.

Kabul CT-REL-01: R3 checklist ile release manifest karşılaştırılır; eksik zorunlu test veya ileri profilin yanlışlıkla desteklenmiş ilan edilmesi gate'i durdurur.

### 35.2. Mutability, modül ve Decimal

- **LANG-001 MUST (FR-004/014):** let yalnızca binding yeniden atamasını engeller. Managed koleksiyon alias'ları aynı nesneyi görür; var ile yeniden atama diğer alias'ı değiştirmez. İlk profil field assignment içermez. Derin immutable garantisi yalnızca açıkça immutable veri kopyaları için verilir.
- **MOD-001 MUST (FR-014):** EXE-001 korunur. Import yolu proje kökü altında canonical dosyaya çözülür; `std` rezerve namespace'tir. Symlink ile kök dışına çıkış reddedilir. Aynı modül canonical kimlikle bir kez yüklenir. Import edilen son segment çakışırsa diagnostic; örtük arama yolu yoktur. İlk profilde top-level fonksiyon ve tipler export edilir, yerel binding export edilmez. Paket profili §37 ile genişletilir.
- **NUM-001 MUST (FR-032, Decimal profili):** Decimal 34 anlamlı basamak, decimal128 sonlu aralık (normal adjusted exponent -6143..6144, en küçük pozitif subnormal 1e-6176), round-to-nearest ties-to-even; NaN ve Infinity Decimal değerleri değildir. +,-,*,/ işlemleri exact ara sonuçtan bir kez yuvarlanır; taşma ve sıfıra bölme panic; subnormal/underflow aynı rounding ile sıfıra kadar izinlidir. Scale sabit değildir; parasal iki basamak uygulama politikasıdır. Decimal/Float örtük dönüşümü yoktur. Decimal × Int kesin operand dönüşümü ardından aynı rounding uygulanır. Kütüphane seçimi PoC'ye bağlıdır.

Kabul CT-LANG-01: alias ve reassignment testleri; CT-MOD-01: cycle, duplicate, symlink escape, canonical import; CT-NUM-01: 34 basamak, ties-even, subnormal, overflow ve interpreter/AOT eşdeğerliği. Decimal production desteği R8'e atanır; R1–R3'te syntax tanınabilir ancak desteklenmeyen Decimal işlemi diagnostic ile reddedilir. Bu release sınırlaması TYP-005'in ileri profil yükümlülüğünü kaldırmaz.

### 35.3. FFI ve concurrency genişletme sözleşmesi

- **FFI-003 MUST (FR-022/031, R8):** ABI-001/002 geçerlidir. İlk FFI profili Linux x86_64 SysV, C çağrısı ve açık C wrapper export'u; fixed-width scalar ve repr-C kayıtlar için C harness ile sizeof/alignof/offsetof doğrulanır. Bool, managed değerler, variadic ve callback doğrudan geçmez. Opaque handle yalnızca kayıtlı canlı handle ile çözülür. Borrowed buffer uzunluğu açıkça aktarılır; yabancı kodun sözleşmeye uyması güvenlik önkoşuludur. FFI syntax ve linker seçenekleri ayrı profil onayı olmadan etkinleştirilmez.
- **CON-002 MUST (FR-019–021, R8):** CON-001 tek thread MVP sınırı korunur. İleri profil structured task scope kullanır; scope çıkışı child task'ların tamamlanmasını veya cancellation sonrası join edilmesini bekler. Cancellation kooperatiftir, safepoint'te gözlenir; zorla thread öldürme yoktur. Managed mutable heap thread'ler arasında paylaşılmaz; immutable kopya mesajları FIFO (tek sender/receiver çifti), senkronize native handle açık API üzerinden kullanılır. Native handle synchronization acquire/release ilişkisi kurar; scheduler sırası garanti edilmez. GC thread-local heap üzerinde root tarar; worker'lar heap pointer taşımaz. Bloklayan yabancı çağrı cancellation garantisi dışındadır. Async syntax ve scheduler PoC onayı release şartıdır.

Kabul CT-FFI-03: C roundtrip/layout, handle release, borrowed buffer sözleşme testi; CT-CON-02: join, cancellation, FIFO, paylaşım reddi, race stress ve GC root testi. Deadlock freedom iddiası yoktur.

## 36. AI provider, güvenlik ve maliyet sözleşmesi

- **AI-POL-001 MUST (DC-011, AIR-003/004/005/027, SEC-003/020):** Offline build hiçbir ağ bağlantısı açmaz; locked dependency yoksa hata verir. AI offline profili yalnızca in-process veya açıkça izinli loopback model endpoint'i kullanabilir; allow_network=false harici ağ ve LAN erişimini engeller. Kurum içi LAN ayrı connected-local profildir. Cloud profili açık opt-in, endpoint allowlist ve veri gönderme izni gerektirir. Fallback aynı veya daha dar izinlerle çalışır; offline → cloud otomatik geçiş yasaktır. İzinler retry ve redirect dahil her çağrıda yeniden kontrol edilir. Model alias config ile çözülür; kaynakta fiziksel endpoint veya secret bulunmaz.
- **AI-CAP-001 MUST (AIR-019/043):** Provider adapter capability descriptor döndürür: text, structured, streaming, tools, embeddings, multimodal, cancellation, usage reporting, version pinning. Her özellik supported/unsupported/unknown durumundadır; unknown destek sayılmaz. Unsupported işlem açık typed Err döndürür, sessiz emülasyon yoktur; structured emülasyon yalnız descriptor açıkça emulated bildirirse ve kullanıcı/policy açık opt-in verirse kullanılabilir; unknown reddedilir. R3 Ollama, bir cloud adapter (öneri: OpenAI uyumlu API) ve mock için ortak text/structured testleri gerekir; structured emülasyon varsa descriptor bunu açıkça belirtir ve doğrulama zorunludur. Model değiştirme aynı yetenek garantisi vermez.
- **AI-OUT-001 MUST (AIR-007/030/042):** Request durumları created, authorized, dispatched, completed/failed/cancelled. Typed output UTF-8 JSON ve şema doğrulamasından geçer; duplicate key, eksik zorunlu alan, beklenmeyen alan, yanlış tip ve limit aşımı Err(InvalidOutput) üretir. Kısmi streaming sonucu typed değer olarak dönmez. Retry yalnızca izinli geçici hata veya doğrulama hatası için, toplam timeout ve bütçe içinde yapılır. Timeout/cancel sonrası geç gelen yanıt kullanılmaz. Şema doğrulaması factual accuracy garantisi değildir.
- **AI-COST-001 MUST (AIR-017/018, SEC-017):** Token ve maliyet limitleri request öncesi kontrol edilir. Cloud çağrısı için fiyat tarifesi, input/output üst sınırı ve retry dahil en kötü durum maliyet rezervasyonu atomik yapılır; eşzamanlı istekler aynı ledger'ı kullanır. Fiyat veya üst sınır bilinmiyorsa strict budget modunda çağrı reddedilir. max_cost_usd=0 yalnızca doğrulanmış sıfır API ücreti olan provider'a izin verir; elektrik/donanım maliyeti hariçtir. Gerçek usage ile rezervasyon uzlaştırılır; belirsiz usage rezervasyonu korur. Harici provider'ın sözleşme dışı faturalandırması için mutlak garanti verilmez; aşım tespitinde yeni çağrılar durdurulur ve audit kaydı oluşturulur.
- **SEC-THR-001 MUST (SEC-001–025, AIR-015/022/024):** Korunan varlıklar kaynak kodu, secret, kullanıcı verisi, model çıktısı, bütçe, build artifact ve audit kaydıdır. Güven sınırları: compiler/host, provider adapter, dış model, tool process, registry. Model çıktısı ve dış doküman güvenilmeyen girdidir. Tehditler: prompt injection, secret exfiltration, path traversal, SSRF/redirect, yetkisiz process, dependency tampering, bütçe tüketimi. Default deny; tool çağrısı şema + capability + kullanıcı onayı ile broker üzerinden yapılır. Model çıktısı doğrudan shell veya compiler execution değildir. Dosya canonical path kontrolü, network allowlist, secret redaction, process isolation ve audit uygulanır. OS isolation doğrulanmadan untrusted native tool çalıştırılmaz. Sandbox model sağlayıcısının kendi altyapısını kapsamaz. AI kaynak kodu upload ayrı izin gerektirir; audit ham secret içermez.

Kabul CT-AI-POL-01: offline packet capture, loopback allow/deny, cloud fallback ve redirect reddi. CT-AI-CAP-01: üç adapter capability matrix ve unsupported/unknown testleri. CT-AI-OUT-01: malformed JSON, duplicate key, yanlış tip, timeout, cancel, retry. CT-AI-COST-01: concurrent reservation, sıfır bütçe, bilinmeyen tarife, geç usage ve retry. CT-SEC-THR-01: injection corpus, path escape, secret leakage, SSRF, yetkisiz tool ve package tampering; hiçbir testte yetkisiz yan etki gerçekleşmemelidir. Prompt injection'ın tamamen önlenmesi garanti edilmez.

## 37. Paket yönetimi ve uyumluluk

- **PKG-001 MUST (R8, §21, NFR-020):** Manifest SemVer sürüm aralıklarını, registry ve doğrudan bağımlılıkları belirtir. Resolver tek paket adı için tek sürüm seçer; adaylar en yüksek uyumlu sürümden başlayarak deterministik backtracking ile değerlendirilir. Çözüm yoksa çatışma zinciri gösterilir. Lockfile exact sürüm, kaynak, içerik SHA-256 ve transitif graph içerir. Locked build çözüm değiştirmez; offline cache miss hata verir. Update açık komuttur. Paket extraction kök dışına yazamaz; integrity doğrulanmadan kod çalıştırılmaz. İlk paket profili build script çalıştırmaz. Registry imza doğrulaması ve SBOM stable gate kapsamındadır.
- **COMP-001 MUST (NFR-024/025, DC-016):** v1 öncesi breaking değişiklikler minor release ile ve migration notuyla yapılabilir; patch sürümleri belgelenmiş davranışı bozmaz (güvenlik düzeltmeleri belgelenir). v1 sonrası SemVer: public source API ve dil semantiği minor/patch içinde uyumlu, breaking değişiklik major sürümde. Binary ABI yalnızca ilan edilen C ABI profilinde aynı major içinde garanti edilir; compiler internal IR ve managed layout public ABI değildir. Lockfile format sürümü ve minimum toolchain manifestte belirtilir. R9 bakım planı, destek kapsamı ve sorumlu onayı zorunludur. LTS süresi finansman ve bakım kapasitesi onaylanmadan taahhüt edilmez.

Kabul CT-PKG-01: conflict, deterministic resolve, hash mismatch, offline miss, archive traversal. CT-COMP-01: önceki stable source corpus, C ABI harness ve lockfile migration testleri.

## 38. Ölçüm, uygulanabilirlik ve proje kapasitesi

### 38.1. Benchmark protokolü

**BEN-001 MUST:** Önerilen referans: Linux x86_64, Ubuntu 24.04 LTS, Ryzen 5 5600, 16 GiB RAM, SSD; gerçek makine kimliği, kernel, Rust/LLVM/C compiler sürümü, CPU governor ve build flags raporda kaydedilir. Bu donanım henüz temin edilmiş değildir. İzole makinede 5 warm-up ve 30 ölçüm; cold build için her tekrarda temiz build dizini ve yeni compiler process, OS page cache durumu ayrıca raporlanır. Ağ kapalı, bağımlılıklar önceden hazır. Median ve p95 raporlanır; aşağıdaki hedefler median için, aksi belirtilmedikçe. Başarısız koşu gizlenmez. Release profili için hedef geçilemezse ürün sahibi gerekçeli değişiklik veya erteleme onaylar; hedef otomatik değiştirilmez.

| ID | Ölçüm | Kabul hedefi | Gate |
|---|---|---|---|
| NFR-001 | Hello World AOT, compile+link wall time | <1 s | R2 |
| NFR-002 | 100 modüllü sabit fixture'da tek fonksiyon gövdesi değişimi, incremental build | <500 ms | R8 |
| NFR-003 | `aiplus --version` process wall time | <50 ms | R2 başlangıç / R3 tekrar |
| NFR-004 | Minimal Hello World CLI program peak RSS, AI kapalı | <20 MB (decimal) | R2 |
| NFR-005 | Stripped release executable, runtime dahil, dinamik OS libc hariç; dağıtılan ek runtime dosyaları ayrıca raporlanır | <2 MB (decimal) | R2 |
| NFR-006 | Integer loop, float dot product, matrix multiplication; aynı algoritma/girdi, LLVM -O2 ve Clang -O2, tek thread, fast-math kapalı | her fixture C süresi / AI++ süresi >=0.80 | R2 |

**BEN-002 MUST (NFR-009/AIR-035):** Aynı kaynak, lockfile, toolchain, hedef, flags ve normalize build path ile iki temiz build byte-identical executable üretir. Timestamp, rastgele sıra ve absolute path kontrol edilir. AI generation build dışında kalır. CT-REPRO-01 SHA-256 eşitliği ve ağ erişimi olmaması ile doğrular. Platformlar arası bit eşitliği garanti edilmez.

**POC-001 MUST:** POC-GC-01 allocation stress, cyclic graph, pause p50/p95/max, peak RSS ve binary size ölçer; POC-LLVM-01 BEN-001 cold build ve size ölçer; POC-TYP-01 specialization sayısı, build time ve binary growth ölçer; POC-DEC-01 NUM-001 corpus çalıştırır; POC-ISO-01 OS isolation negatif testleri çalıştırır. Ön fizibilite sonuçları §48’de; tam doğrulama henüz yoktur. LLVM ve GC kararları ancak ölçüm ve ADR onayıyla Accepted olur.

### 38.2. Kaynak ve takvim

**PLAN-001 MUST:** §26 36 aylık roadmap tahmindir, teslimat garantisi değildir. §29 $588,000 örneği doğrulanmış bütçe değildir. Her release için iş paketi, kişi-ay, bağımlılık, sorumlu rol, QA kapasitesi ve contingency hesaplanır. Önerilen başlangıç rol dağılımı: compiler/type, runtime/backend, AI/security, tooling/QA, teknik lider; kişi sayısı ve ücretler onay bekler. R1–R3 kritik yol: grammar/type → interpreter → runtime/AOT → AI policy/provider → integration/conformance. AI adapter mock çalışması paralel yürütülebilir. Kapasite doğrulanmadan tarih veya finansman taahhüdü verilmez. CT-PLAN-01: onaylı kapasite tablosu ve release iş paketleri karşılaştırılır; açık finansman açığı varsa plan gate'i bekler.

## 39. İzlenebilirlik ve release allocation

Aşağıdaki RTM ilk baseline taslağıdır. Kaynak: mevcut SRS requirement ID'leri ve önceki Quality Gate. Stakeholder kişileri henüz doğrulanmadığından kaynak rolü öneridir: dil çekirdeği geliştiricisi, AI geliştiricisi, güvenlik sorumlusu, ürün sahibi. Test ID'leri planlanmıştır. Grup satırları tekil requirement'ların nihai test mapping'i yerine geçmez; §40 gate öncesinde ayrıntılandırılır.

| Requirement | Tasarım / sözleşme | Release | Test / kanıt |
|---|---|---|---|
| FR-001–005,007,012–016,018,035,040 | SYN/TYP/ERR/EXE/MEM/LANG/MOD | R1–R2 | CT-SYN-01, CT-TYP-01, CT-ERR-01, CT-MEM-01/02, CT-LANG-01, CT-MOD-01 |
| FR-006,008–011,017,022,031–034,038–039 | genişletilmiş syntax, FFI, Decimal, REPL, tooling | R8 | CT-FFI-03, CT-NUM-01, POC-TYP-01; diğer testler ayrıntılandırılacak |
| FR-019–021 | CON-002 | R8 | CT-CON-02 |
| FR-036–037 | CTR profili | R6 | CT-CTR-01 |
| FR-023–030 | platform/interop ileri profilleri | POST | ayrı conformance planı gerekli |
| AIR-001–007,010,015–020,022–024,027–030,035,038,042–044,050 | AI-POL/CAP/OUT/COST, SEC-THR, BEN-002 | R3 | CT-AI-POL/CAP/OUT/COST-01, CT-SEC-THR-01, CT-REPRO-01 |
| AIR-008,011–013,025 | AI compiler integration | R4 | CT-INT-01 ve ayrı generation testleri |
| AIR-009 | INT | R5 | CT-INT-01 |
| AIR-026 | CTR | R6 | CT-CTR-01 |
| AIR-014,048; AGT-001–018 | Agent profile | R7 | agent conformance ve threat tests |
| AIR-021,032–034,039–041,045–047,049 | AI ecosystem | R8–R9 | capability/evaluation planı |
| AIR-031,036–037; AGT-019–020 | ileri AI | POST | ayrı test planı |
| NFR-001–006,009 | BEN-001/002 | §38 gate | benchmark, CT-REPRO-01 |
| NFR-007,010–011,017–019,023,026 | MEM/SAFE/CON/AI-POL | R1–R3 | CT-MEM-02, CT-SAFE-01, CT-AI-POL-01 |
| NFR-008,012–016,020–022,024–025,029–030 | kalite, paket, uyumluluk, UX | R8–R10 | CT-PKG-01, CT-COMP-01 ve kalite planı |
| NFR-027–028 | platform genişlemesi | POST | platform conformance |
| SEC-001–012,015–021,023–025 | SEC-THR, AI-POL/COST | R3; tool-specific kontroller R7 | CT-SEC-THR-01, CT-AI-COST-01 |
| SEC-013–014,022 | PKG | R8–R10 | CT-PKG-01 ve supply-chain tests |
| AIF-005–007, UX-004,012 | grammar, JSON diagnostics, formatter | R1–R3 | golden diagnostics, formatter idempotence |
| diğer AIF/UX ve DC | ürün ilkeleri ve developer ecosystem | R4–R10 | tekil eşleştirme sonraki revizyon |

R1 generic desteği TYP-003 kapsamında çekirdek specialization ile sınırlıdır; R8 FR-008 tam profil (interface constraints dahil) anlamındadır. R3 AI güvenlik kontrolleri yalnızca etkin yeteneklere uygulanır; agent tool execution R7'ye kadar kapalıdır. R3 model/prompt provenance, provider sürüm pinning yoksa bunu açıkça kaydeder; aynı AI çıktısı garanti edilmez. R3 AI kod versiyonlama AIR-025'in R4 generation özelliği etkinleşmeden uygulanabilir sayılmaz.

## 40. High severity remediation ve karar yönetimi

ADR-007 offline/fallback policy; ADR-008 provider capability ve strict budget; ADR-009 release profilleri; ADR-010 package resolver ve compatibility; ADR-011 benchmark protocol; ADR-012 concurrency isolation. Tümü Proposed. §22 ve §31 teknoloji seçimleri öneridir; yalnızca onay kaydı Accepted yapabilir. Ürün sahibi, teknik reviewer ve QA onayı beklenmektedir. Alternatif LLVM backend değerlendirmesi POC-LLVM-01 sonuçlarına göre Cranelift veya başka backend ile aynı fixture üzerinde yapılabilir; değişiklik ADR gerektirir.

| Bulgu | Çözüm referansı | Planlanan kanıt | Durum |
|---|---|---|---|
| F-03 | AI-POL-001 | CT-AI-POL-01 | RESOLVED-IN-DRAFT |
| F-04 | SAFE-001, FFI-003 | CT-FFI-03 | RESOLVED-IN-DRAFT |
| F-05 | LANG-001 | CT-LANG-01 | RESOLVED-IN-DRAFT |
| F-06 | AI-POL-001 | CT-AI-POL-01 | RESOLVED-IN-DRAFT |
| F-07 | REL-001/002 | CT-REL-01 | RESOLVED-IN-DRAFT |
| F-15 | CON-002 | CT-CON-02 | RESOLVED-IN-DRAFT |
| F-16 | FFI-003 | CT-FFI-03 | RESOLVED-IN-DRAFT |
| F-17 | MOD-001 | CT-MOD-01 | RESOLVED-IN-DRAFT |
| F-18 | PKG-001 | CT-PKG-01 | RESOLVED-IN-DRAFT |
| F-19 | AI-OUT-001 | CT-AI-OUT-01 | RESOLVED-IN-DRAFT |
| F-20 | NUM-001 | CT-NUM-01 | RESOLVED-IN-DRAFT |
| F-21 | SEC-THR-001 | CT-SEC-THR-01 | RESOLVED-IN-DRAFT |
| F-28 | BEN-001 | POC-LLVM-01 | VALIDATION-PENDING |
| F-29 | BEN-001 | POC-GC-01 | VALIDATION-PENDING |
| F-30 | BEN-001 | NFR-006 benchmark | VALIDATION-PENDING |
| F-31 | PLAN-001 | CT-PLAN-01 | VALIDATION-PENDING |
| F-32 | AI-CAP-001 | CT-AI-CAP-01 | VALIDATION-PENDING |
| F-33 | AI-COST-001 | CT-AI-COST-01 | VALIDATION-PENDING |
| F-36 | BEN-001 | benchmark report | RESOLVED-IN-DRAFT |
| F-37 | BEN-002 | CT-REPRO-01 | RESOLVED-IN-DRAFT |
| F-38 | SEC-THR-001 | CT-SEC-THR-01 | RESOLVED-IN-DRAFT |
| F-46 | §39 RTM | tekil mapping review | PARTIAL — tekil RTM gerekli |
| F-47 | REL-002, §39 | CT-REL-01 | PARTIAL — tekil RTM gerekli |
| F-54 | §40 ADR status | approval record | RESOLVED-IN-DRAFT |
| F-64 | REL-001, §39 | release allocation review | PARTIAL — tekil RTM gerekli |
| F-65 | REL-001 | CT-REL-01 | RESOLVED-IN-DRAFT |
| F-66 | PLAN-001, REL-001 | work package review | RESOLVED-IN-DRAFT |
| F-67 | POC-001, §40 | POC-LLVM-01 | VALIDATION-PENDING |
| F-68 | COMP-001 | CT-COMP-01 | RESOLVED-IN-DRAFT |


### 40.1. Gate durumu ve açık işler

29 yüksek bulgunun 19'u doküman düzeyinde çözüm önerisine, 7'si teknik/kapasite doğrulama planına, 3'ü kısmi RTM/release mapping çözümüne sahiptir. 10 önceki kritik bulgu §34 kapsamında çözüm taslağıdır; yeniden review gerekir. 25 orta ve 6 düşük bulgu v0.4.0 tarihinde açık kalmıştır; v0.6.0 güncel durum için §46 geçerlidir. Quality Gate PASS verilmez. Ürün sahibi ADR, MVP kapsamı, benchmark donanımı, cloud adapter ve finansman varsayımlarını onaylamalıdır. Tekil RTM, ileri syntax/API profilleri, test fixture kaynakları ve gerçek PoC sonuçları tamamlanmalıdır. Hiçbir benchmark veya conformance testi bu doküman revizyonu sırasında yürütülmemiştir.


## 41. v0.6.0 normatif ek — semantik ve kalite sözleşmeleri

Bu ek v0.5.0 ve v0.6.0 düzeltmelerini birlikte içerir. §41–46 önceki çelişen genel ifadelerin üzerinde geçerlidir. Ürün öncelikleri korunur; yeni ölçüm eşikleri ve release atamaları Proposed durumundadır. MUST bağlayıcı, SHOULD gerekçeli sapmaya açık, MAY isteğe bağlıdır; eski COULD, MAY ile eş anlamlıdır. “Desteklenmeli” SHOULD olarak okunur; açık MUST daha üstündür. Tasarım ilkeleri normatif ürün gereksinimi değil, türetme kaynaklarıdır.

| ID | Normatif sözleşme | Kabul kriteri / yöntem |
|---|---|---|
| QL-001 | Model alias'ı proje konfigürasyonunda provider ve model kimliğine çözülmelidir; `local:default` bir alias olup doğrudan provider seçimi değildir. Bilinmeyen alias hata verir. | CT-QL-01: iki izinli provider arasında aynı kaynakla geçiş; bilinmeyen alias reddi; offline ihlali yok. |
| QL-002 | Streaming AIR-041 ve NFR-014 aynı SHOULD yükümlülüğüdür. Akış parçaları sıralı teslim edilir; terminal hata veya başarı bir kez bildirilir; cancellation sonrası yeni parça teslim edilmez. | CT-QL-02: mock parçalı yanıt, hata ve iptal. |
| META-001 | POST reflection profili onaylanırsa yalnızca açıkça yayımlanmış tip metadata'sını okuyabilir; private alan erişimi ve runtime tip mutasyonu kapsam dışıdır. FR-027 MAY, POST olarak kalır. | CT-META-01: public metadata okunur, private alan reddedilir. |
| META-002 | FR-028 POST compile-time execution profili yalnızca deterministik saf hesaplamaları desteklemelidir; ağ, saat, rastgelelik, dosya ve AI erişimi yasaktır. Adım ve bellek sınırı yapılandırılır; aşım diagnostic üretir. | CT-META-02: sabit hesap, yasak I/O, sonsuz döngü limit testi. |
| COMP-002 | COMP-001 kapsamında stable major sürüm içinde belgelenmiş kaynak ve API uyumluluğu korunmalıdır. Binary/ABI uyumluluğu yalnızca açıkça ilan edilen ABI profili için geçerlidir. Paketler lockfile ile sabitlenir. Pre-1.0 kırıcı değişiklikler migration notu gerektirir. | CT-COMP-02: önceki stable corpus yeniden derlenir; ABI harness yalnız ilan edilen profilde çalışır. |
| UXQ-001 | Diagnostics her hata için kararlı kod, kaynak dosya, başlangıç/bitiş aralığı ve açıklama sunmalıdır; JSON alanları locale değişiminden etkilenmez. | CT-UXQ-01: R3 İngilizce golden hatalar; R8 Türkçe/İngilizce locale, aynı kod/aralık ve JSON şeması. |
| UXQ-002 | R3 CLI klavye ile tamamen kullanılabilir olmalıdır; renk kapatılabilmeli, bilgi yalnız renkle verilmemelidir. R8 GUI/playground hedefi WCAG 2.2 AA uygulanabilir kriterleri ve yeniden atanabilir kısayollardır. | CT-UXQ-02: renksiz çıktı, klavye görevleri, ekran okuyucu ve GUI erişilebilirlik incelemesi. |
| UXQ-003 | UTF-8 kaynak ve çıktı; R8 diagnostic katalogları en az en/tr, eksik çeviride en fallback; kod ve sayısal literal locale bağımsızdır. | CT-UXQ-03: Türkçe karakterler, bozuk UTF-8 reddi, locale karşılaştırması. |
| QA-001 | Syntax minimalizmi çekirdek EBNF, rezerve keyword listesi ve tek canonical formatter ile denetlenmelidir; yeni keyword ADR gerekçesi gerektirir. | CT-QA-01: grammar/lexer keyword eşitliği, formatter idempotence, değişiklik review. |
| QA-002 | NFR-008 compiler crate'lerinde line coverage en az %85 hedefidir; generated code ve third-party hariç tutulur, hariç listesi raporlanır. Branch coverage ayrıca raporlanır. | CT-QA-02: sabit toolchain ile coverage raporu; eşik altı R9 gate risk kabulü olmadan geçmez. |
| QA-003 | AIF-020 token verimliliği 30 sabit eşdeğer görevde aynı tokenizer sürümüyle ölçülmelidir; Python/Rust karşılaştırması, medyan ve p95 token sayısı raporlanır. Henüz üstünlük eşiği onaylanmamıştır. | CT-QA-03: corpus hash, tokenizer sürümü ve tekrar üretilebilir rapor; üstünlük iddiası eşik onayına bağlı. |
| QA-004 | §25.1 öğrenme KPI'ları ilk kez AI++ kullanan, temel programlama bilen en az 10 katılımcıyla ölçülmelidir. Kurulum ayrı ölçülür; görev başlangıcı hazır ortamdır; medyan hedefler 5 dk Hello World, 60 dk CLI, 30 dk AI, 1 gün REST (8 saat). | CT-QA-04: görev rubric'i, başarı oranı ve medyan; başarısızlar ayrıca raporlanır, yalnız başarılıların süresiyle gate geçilmez. Önerilen başarı eşiği %80. |
| QA-005 | AIR-046/049 değerlendirmesi doğrulanabilir görevlerde factual error, schema error, unsupported claim ve policy violation kategorilerini ayrı raporlamalıdır. Model/prompt/corpus sürümü kaydedilir; doğrulanmamış çıktı gerçek diye işaretlenmez. | CT-QA-05: 50 sabit mock/etiketli görev; policy bypass kabul edilmez; factual başarı eşiği gerçek model pilotundan sonra onaylanır. |
| QA-006 | FR-007 struct ve enum; AIR-042 timeout ve cancellation ayrı doğrulanmalıdır; ana ID korunur, alt testler A/B olarak ayrılır. | CT-FR-007-A/B ve CT-AIR-042-A/B ayrı sonuç üretir. |

### 41.1. Özellik bağımlılıkları

Pattern matching → enum representation + type checking + exhaustiveness; generic pattern için ayrıca TYP-003. Basit pattern matching için global inference şart değildir. R8 genişletilmiş pattern syntax onaylanmadan destek ilan edilmez. Reflection → metadata; compile-time execution → deterministic evaluator + resource limits; FFI → ABI + SAFE; concurrency → CON + MEM; agent → AI-CAP + SEC-THR + AI-COST. CT-DEP-01: release manifest bağımlılıkları topolojik doğrular; eksik önkoşul gate'i durdurur.

## 42. Standart kütüphane, araç ve test sözleşmeleri

§16 modül adları korunur. Aşağıdaki kimlikler modül kapsamını izler; API isimleri önerilen minimum yüzeydir, syntax ve imzalar ilgili profil onayında kesinleşir. R1–R3 için core, io, collections, string, math, encoding/json, test ve ai temel yüzeyi; diğerleri R8, AI ileri modülleri ilgili AIR profili. Decimal primitive R1; std.decimal geniş API R8; Decimal PoC R1 giriş şartıdır. Her modül belgelenmiş tipler, hata sonuçları ve kaynak sahipliği sunmalıdır; desteklenmeyen API sessiz stub olamaz.

| ID | Modül / yüzey | Kabul testi |
|---|---|---|
| LIB-001 | `std.core` — Temel fonksiyonlar | CT-LIB-001: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-002 | `std.io` — Girdi ve çıktı | CT-LIB-002: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-003 | `std.fs` — Dosya sistemi | CT-LIB-003: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-004 | `std.os` — İşletim sistemi | CT-LIB-004: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-005 | `std.process` — Process yönetimi | CT-LIB-005: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-006 | `std.collections` — Veri yapıları | CT-LIB-006: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-007 | `std.string` — Metin işleme | CT-LIB-007: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-008 | `std.math` — Matematik | CT-LIB-008: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-009 | `std.decimal` — Finansal hesaplama | CT-LIB-009: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-010 | `std.time` — Tarih ve zaman | CT-LIB-010: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-011 | `std.regex` — Regular expressions | CT-LIB-011: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-012 | `std.crypto` — Kriptografi | CT-LIB-012: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-013 | `std.encoding` — Encoding | CT-LIB-013: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-014 | `std.json` — JSON | CT-LIB-014: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-015 | `std.csv` — CSV | CT-LIB-015: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-016 | `std.net` — Ağ işlemleri | CT-LIB-016: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-017 | `std.http` — HTTP | CT-LIB-017: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-018 | `std.sync` — Synchronization | CT-LIB-018: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-019 | `std.async` — Asenkron programlama | CT-LIB-019: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-020 | `std.log` — Logging | CT-LIB-020: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-021 | `std.test` — Test | CT-LIB-021: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-022 | `std.compress` — Sıkıştırma | CT-LIB-022: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-023 | `std.ffi` — Diğer dillerle entegrasyon | CT-LIB-023: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-024 | `std.security` — Güvenlik | CT-LIB-024: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-025 | `std.ai` — Temel AI API | CT-LIB-025: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-026 | `std.ai.models` — Model yönetimi | CT-LIB-026: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-027 | `std.ai.providers` — Provider sistemi | CT-LIB-027: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-028 | `std.ai.prompt` — Prompt yönetimi | CT-LIB-028: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-029 | `std.ai.agent` — Agent geliştirme | CT-LIB-029: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-030 | `std.ai.tools` — Tool calling | CT-LIB-030: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-031 | `std.ai.memory` — Agent memory | CT-LIB-031: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-032 | `std.ai.context` — Context management | CT-LIB-032: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-033 | `std.ai.embedding` — Embeddings | CT-LIB-033: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-034 | `std.ai.vector` — Vector işlemleri | CT-LIB-034: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-035 | `std.ai.rag` — Retrieval-Augmented Generation | CT-LIB-035: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-036 | `std.ai.vision` — Görüntü analizi | CT-LIB-036: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-037 | `std.ai.audio` — Ses işleme | CT-LIB-037: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-038 | `std.ai.cache` — AI caching | CT-LIB-038: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-039 | `std.ai.security` — AI güvenliği | CT-LIB-039: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-040 | `std.ai.eval` — AI değerlendirme | CT-LIB-040: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-041 | `std.ai.test` — AI test ve mock | CT-LIB-041: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-042 | `std.ai.cost` — Maliyet yönetimi | CT-LIB-042: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-043 | `std.ai.mcp` — MCP entegrasyonu | CT-LIB-043: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-044 | `std.ai.workflow` — AI workflow | CT-LIB-044: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |
| LIB-045 | `std.ai.guard` — AI çıktı kontrolleri | CT-LIB-045: belgelenmiş API için geçerli girdi, sınır, geçersiz girdi ve hata sözleşmesi; I/O varsa izin reddi; kaynak varsa cleanup. |

- LIB profili tamamlanmadan API conformance iddiası yapılamaz. Her public API için signature, precondition, postcondition, error ve örnek fixture gerekir. İlgili release geliştirme girişinde API sözleşmesi ve fixture manifesti reviewer onayına sunulur; onaysız kapsam BLOCKED (QG-10). §16 liste kapsamı korunur.
- TOOL-001: CLI komutları belgelenmiş argüman ve exit status sunmalıdır: 0 başarı, 1 işlem/derleme hatası, 2 kullanım hatası. JSON modunda stdout yalnız JSON, log stderr. CT-TOOL-01: geçerli/geçersiz komut ve pipe testi.
- TOOL-002: formatter aynı kaynakta ikinci çalıştırmada byte-identical çıktı vermelidir; yorumlar ve program semantiği korunur. CT-TOOL-02: golden corpus ve parse eşdeğerliği.
- TOOL-003: debugger R8 profilinde breakpoint, step, stack ve yerel değişken inceleme sözleşmesi sunmalıdır; optimize edilmiş değişken yoksa açıkça bildirilir. CT-TOOL-03: debug fixture.
- TOOL-004: AIF JSON arayüzleri schema_version, stable ID ve source span içerir; major schema değişikliği compatibility notu gerektirir. CT-TOOL-04: schema validation ve eski client fixture.

R3 public AI API tek aktif istek kabul eder; ek istek typed hata verir. Maliyet ledger atomik rezervasyon ve iç stress testine tabidir. R3 generated code üretimi ve response cache kapalıdır; R4 provenance zorunlu, R8 cache tenant/policy/model ayrımı zorunludur. R1–R3 yerel bağımlılık içerik hash doğrulaması zorunludur; registry çözümleme R8.

## 43. Tekil RTM ve doğrulama yönetimi

Her satırın kaynağı v0.4.0 SRS ilgili ID'sidir; stakeholder rolleri öneridir, gerçek kaynak kişi doğrulanmamıştır. Test ID'leri benzersiz planlanan kanıtlardır. §39 grup eşlemeleri tarihsel özet olarak korunur; aşağıdaki release atamaları yetkili Proposed tahsislerdir; §39 yalnız tarihsel özet olup release gate kaynağı değildir. DC satırları tasarım ilkesi incelemesidir. Genel test satırları ilgili normatif profil ve §41–42 sözleşmeleriyle birlikte okunur; ileri profil fixture'ları henüz tamamlanmamıştır.

| ID | Kaynak ifade | Kaynak rolü (öneri) | Release | Tasarım referansı | Test / kabul kanıtı |
|---|---|---|---|---|---|
| DC-001 | Simplicity First | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-001: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-002 | AI-Native | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-002: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-003 | AI Optional | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-003: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-004 | Safety First | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-004: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-005 | Deterministic Core | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-005: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-006 | Human Readable | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-006: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-007 | Machine Readable | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-007: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-008 | Explicit Behavior | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-008: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-009 | Minimal Syntax | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-009: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-010 | No Vendor Lock-In | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-010: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-011 | Offline First | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-011: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-012 | Privacy First | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-012: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-013 | Secure by Default | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-013: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-014 | One Toolchain | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-014: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-015 | Portable by Design | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-015: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-016 | Backward Compatibility | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-016: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-017 | Open Ecosystem | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-017: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-018 | Resource Efficiency | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-018: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-019 | Human Control | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-019: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| DC-020 | Verifiable AI | Ürün sahibi | Tüm profiller | §4, §34–46 | VT-DC-020: ADR review: ilkeye aykırı karar gerekçesiz kabul edilmez |
| FR-001 | Minimal ve tutarlı syntax | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-001: CT-QA-01 + CT-SYN-01 |
| FR-002 | Statik tip kontrolü | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-002: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-003 | Type inference | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-003: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-004 | Değişken ve sabit tanımlama | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-004: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-005 | Fonksiyonlar | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-005: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-006 | Lambda expressions | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-006: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-007 | Struct ve enum | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-007: struct ve enum ayrı pozitif/negatif fixture (A/B) |
| FR-008 | Generics | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-008: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-009 | Interface | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-009: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-010 | Composition | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-010: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-011 | Pattern matching | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-011: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-012 | Null safety | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-012: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-013 | Result tabanlı hata yönetimi | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-013: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-014 | Modüler programlama | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-014: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-015 | Otomatik bellek yönetimi | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-015: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-016 | Bounds checking | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-016: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-017 | String interpolation | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-017: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-018 | Unicode desteği | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-018: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-019 | Structured concurrency | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-019: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-020 | Async/await | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-020: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-021 | Multithreading | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-021: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-022 | C ABI interoperability | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-022: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-023 | Python interoperability | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-023: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-024 | JavaScript interoperability | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-024: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-025 | WebAssembly | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-025: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-026 | Cross-compilation | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-026: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-027 | Reflection | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-027: CT-META-01: metadata sınırı |
| FR-028 | Compile-time execution | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-028: CT-META-02: saf evaluator |
| FR-029 | SIMD | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-029: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-030 | GPU computing | Dil geliştiricisi | POST | §9.9–9.12, §17, §35, §41 | VT-FR-030: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-031 | Kontrollü unsafe blokları | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-031: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-032 | Decimal veri tipi | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-032: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-033 | REPL | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-033: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-034 | Incremental compilation | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-034: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-035 | Deterministik kaynak temizleme | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-035: CT-MEM-01: LIFO cleanup |
| FR-036 | Design by Contract | Dil geliştiricisi | R6 | §9.9–9.12, §17, §35, §41 | VT-FR-036: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-037 | Effect system | Dil geliştiricisi | R6 | §9.9–9.12, §17, §35, §41 | VT-FR-037: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-038 | Native shared library üretimi | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-038: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-039 | Static linking | Dil geliştiricisi | R8 | §9.9–9.12, §17, §35, §41 | VT-FR-039: conformance: geçerli örnek kabul, geçersiz örnek diagnostic; profil semantiğiyle eşleşme |
| FR-040 | Explicit resource management | Dil geliştiricisi | R1 | §9.9–9.12, §17, §35, §41 | VT-FR-040: CT-MEM-01: explicit cleanup |
| AIR-001 | Yerleşik AI standart kütüphanesi | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-001: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-002 | Universal AI provider interface | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-002: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-003 | Local LLM desteği | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-003: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-004 | Cloud LLM desteği | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-004: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-005 | AI olmadan derleme | AI geliştiricisi | R1 | §10–15, §36, §41 | VT-AIR-005: ağ ve provider kapalı interpreter/check; R2 offline AOT; R3 tekrar; CT-REPRO-01 |
| AIR-006 | Deterministik compiler | AI geliştiricisi | R1 | §10–15, §36, §41 | VT-AIR-006: aynı girdide AST/diagnostic eşitliği R1; R2 iki temiz binary SHA-256; R3 tekrar |
| AIR-007 | AI çıktılarının tip doğrulaması | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-007: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-008 | AI kaynak kodu üretimi | AI geliştiricisi | R4 | §10–15, §36, §41 | VT-AIR-008: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-009 | Intent-based programming | AI geliştiricisi | R5 | §10–15, §36, §41 | VT-AIR-009: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-010 | AI hata analizi | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-010: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-011 | AI kod optimizasyonu | AI geliştiricisi | R4 | §10–15, §36, §41 | VT-AIR-011: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-012 | AI test üretimi | AI geliştiricisi | R4 | §10–15, §36, §41 | VT-AIR-012: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-013 | AI dokümantasyon üretimi | AI geliştiricisi | R4 | §10–15, §36, §41 | VT-AIR-013: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-014 | Agent programming | AI geliştiricisi | R7 | §10–15, §36, §41 | VT-AIR-014: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-015 | AI sandbox | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-015: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-016 | AI permission management | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-016: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-017 | Token kontrolü | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-017: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-018 | AI maliyet kontrolü | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-018: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-019 | Model değiştirme | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-019: CT-QL-01: alias geçişi |
| AIR-020 | Audit logging | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-020: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-021 | AI response caching | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-021: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-022 | Kaynak kodu gizliliği | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-022: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-023 | Human approval mechanism | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-023: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-024 | Prompt injection risk kontrolleri | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-024: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-025 | AI kod versiyonlama | AI geliştiricisi | R4 | §10–15, §36, §41 | VT-AIR-025: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-026 | Contract-based AI | AI geliştiricisi | R6 | §10–15, §36, §41 | VT-AIR-026: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-027 | AI fallback mekanizması | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-027: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-028 | Prompt versiyonlama | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-028: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-029 | Model versiyonlama | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-029: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-030 | Structured output | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-030: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-031 | Multimodal AI | AI geliştiricisi | POST | §10–15, §36, §41 | VT-AIR-031: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-032 | MCP entegrasyonu | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-032: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-033 | RAG desteği | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-033: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-034 | AI benchmarking | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-034: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-035 | Tekrarlanabilir derleme | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-035: CT-REPRO-01: SHA-256 eşitliği |
| AIR-036 | AI code migration | AI geliştiricisi | POST | §10–15, §36, §41 | VT-AIR-036: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-037 | Multi-agent orchestration | AI geliştiricisi | POST | §10–15, §36, §41 | VT-AIR-037: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-038 | Hassas veri maskeleme | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-038: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-039 | Embedding desteği | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-039: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-040 | Vector database interface | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-040: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-041 | Streaming AI responses | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-041: CT-QL-02: parçalı akış ve iptal |
| AIR-042 | AI timeout ve cancellation | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-042: timeout ve cancellation ayrı mock fixture (A/B) |
| AIR-043 | AI model capability detection | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-043: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-044 | AI kullanım politikaları | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-044: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-045 | AI model routing | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-045: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-046 | AI hallucination risk kontrolleri | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-046: CT-QA-05: etiketli hata ve policy testleri |
| AIR-047 | AI response provenance | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-047: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-048 | Tool calling | AI geliştiricisi | R7 | §10–15, §36, §41 | VT-AIR-048: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-049 | AI evaluation framework | AI geliştiricisi | R8 | §10–15, §36, §41 | VT-AIR-049: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AIR-050 | AI mock provider | AI geliştiricisi | R3 | §10–15, §36, §41 | VT-AIR-050: mock integration: başarı, provider hata ve policy reddi; ilgili capability |
| AGT-001 | Agent tanımlama | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-001: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-002 | Goal management | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-002: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-003 | Tool calling | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-003: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-004 | Agent memory | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-004: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-005 | Agent lifecycle | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-005: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-006 | Permission management | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-006: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-007 | Execution sandbox | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-007: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-008 | Timeout | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-008: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-009 | Iteration limits | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-009: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-010 | Cost limits | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-010: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-011 | Human approval | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-011: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-012 | Multi-agent communication | Agent geliştiricisi | POST | §12, §36 | VT-AGT-012: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-013 | Agent orchestration | Agent geliştiricisi | POST | §12, §36 | VT-AGT-013: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-014 | Audit logging | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-014: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-015 | Agent testing | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-015: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-016 | Agent cancellation | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-016: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-017 | Agent isolation | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-017: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-018 | Structured output | Agent geliştiricisi | R7 | §12, §36 | VT-AGT-018: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-019 | Agent checkpoint | Agent geliştiricisi | POST | §12, §36 | VT-AGT-019: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AGT-020 | Agent recovery | Agent geliştiricisi | POST | §12, §36 | VT-AGT-020: agent integration: ilgili yetenek başarı ve limit/izin reddi |
| AIF-001 | Az sayıda syntax kuralı | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-001: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-002 | Tutarlı anahtar kelimeler | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-002: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-003 | Açık tip sistemi | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-003: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-004 | Standart proje yapısı | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-004: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-005 | Makine tarafından okunabilir gramer | Araç geliştiricisi | R1 | §13, §41–42 | VT-AIF-005: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-006 | JSON formatında AST | Araç geliştiricisi | R3 | §13, §41–42 | VT-AIF-006: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-007 | JSON formatında compiler diagnostics | Araç geliştiricisi | R3 | §13, §41–42 | VT-AIF-007: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-008 | Makine tarafından okunabilir API dokümantasyonu | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-008: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-009 | Yapılandırılmış sembol tablosu | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-009: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-010 | Dependency graph API | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-010: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-011 | Type information API | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-011: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-012 | AI tarafından erişilebilir LSP | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-012: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-013 | Standart kod formatı | Araç geliştiricisi | R3 | §13, §41–42 | VT-AIF-013: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-014 | AI context export | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-014: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-015 | AI kod doğrulama API | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-015: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-016 | AI refactoring API | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-016: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-017 | AI test execution API | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-017: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-018 | Semantik kod arama | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-018: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-019 | Project context indexing | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-019: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-020 | Token verimliliği | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-020: CT-QA-03: tokenizer/corpus raporu |
| AIF-021 | AI eğitim veri seti | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-021: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-022 | Kod üretim benchmark veri seti | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-022: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-023 | Compiler tabanlı AI feedback loop | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-023: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-024 | Güvenli otomatik kod düzeltme | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-024: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| AIF-025 | AI tarafından okunabilir dil spesifikasyonu | Araç geliştiricisi | R8 | §13, §41–42 | VT-AIF-025: schema/golden fixture: belgelenmiş çıktı ve geçersiz girdi |
| NFR-001 | Hello World derleme süresi | QA | R2 | §17–18, §38, §41 | VT-NFR-001: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-002 | Incremental build | QA | R8 | §17–18, §38, §41 | VT-NFR-002: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-003 | CLI startup | QA | R2 | §17–18, §38, §41 | VT-NFR-003: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-004 | Minimal CLI RAM | QA | R2 | §17–18, §38, §41 | VT-NFR-004: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-005 | Minimal binary | QA | R2 | §17–18, §38, §41 | VT-NFR-005: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-006 | Sayısal işlem performansı | QA | R2 | §17–18, §38, §41 | VT-NFR-006: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-007 | AI olmayan uygulama overhead | QA | R3 | §17–18, §38, §41 | VT-NFR-007: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-008 | Compiler test coverage | QA | R9 | §17–18, §38, §41 | VT-NFR-008: CT-QA-02: line coverage ≥ %85 |
| NFR-009 | Reproducible build | QA | R2 | §17–18, §38, §41 | VT-NFR-009: CT-REPRO-01: SHA-256 eşitliği |
| NFR-010 | Offline compilation | QA | R3 | §17–18, §38, §41 | VT-NFR-010: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-011 | AI lazy loading | QA | R3 | §17–18, §38, §41 | VT-NFR-011: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-012 | Model unloading | QA | R8 | §17–18, §38, §41 | VT-NFR-012: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-013 | CPU / RAM / VRAM limits | QA | R8 | §17–18, §38, §41 | VT-NFR-013: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-014 | Streaming AI output | QA | R8 | §17–18, §38, §41 | VT-NFR-014: CT-QL-02: AIR-041 ortak test |
| NFR-015 | AI caching | QA | R8 | §17–18, §38, §41 | VT-NFR-015: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-016 | Concurrent AI requests | QA | R8 | §17–18, §38, §41 | VT-NFR-016: R3 tek aktif istek ve ledger iç stress testi; R8 public concurrency limit testi |
| NFR-017 | Safe subset memory safety (§17.2 SAFE-001) | QA | R1 | §17–18, §38, §41 | VT-NFR-017: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-018 | Safe concurrency sınırı (§17.3 CON-001) | QA | R1 | §17–18, §38, §41 | VT-NFR-018: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-019 | Compiler crash resistance | QA | R1 | §17–18, §38, §41 | VT-NFR-019: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-020 | Dependency integrity | QA | R1 | §17–18, §38, §41 | VT-NFR-020: R1–R3 yerel bağımlılık hash eşleşmesi, değiştirilmiş içerik reddi; R8 registry integrity |
| NFR-021 | Package signing | QA | R8 | §17–18, §38, §41 | VT-NFR-021: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-022 | SBOM generation | QA | R8 | §17–18, §38, §41 | VT-NFR-022: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-023 | Secure defaults | QA | R3 | §17–18, §38, §41 | VT-NFR-023: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-024 | Backward compatibility | QA | R9 | §17–18, §38, §41 | VT-NFR-024: CT-COMP-02: stable corpus |
| NFR-025 | LTS desteği | QA | R9 | §17–18, §38, §41 | VT-NFR-025: onaylı bakım planı ve kapasite kaydı; süre onaysız taahhüt edilmez |
| NFR-026 | Telemetri varsayılan olarak kapalı | QA | R3 | §17–18, §38, §41 | VT-NFR-026: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-027 | Platform bağımsızlık | QA | POST | §17–18, §38, §41 | VT-NFR-027: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-028 | x86_64 ve ARM64 desteği | QA | POST | §17–18, §38, §41 | VT-NFR-028: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| NFR-029 | Erişilebilirlik | QA | R8 | §17–18, §38, §41 | VT-NFR-029: CT-UXQ-02: erişilebilirlik görevleri |
| NFR-030 | Çok dilli dokümantasyon | QA | R8 | §17–18, §38, §41 | VT-NFR-030: §18 hedefi ve §38 ölçüm protokolü; ilgili profil raporu |
| SEC-001 | Default deny permissions | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-001: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-002 | AI filesystem isolation | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-002: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-003 | AI network isolation | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-003: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-004 | Process execution control | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-004: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-005 | Prompt injection risk mitigation | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-005: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-006 | Secret management | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-006: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-007 | Sensitive data masking | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-007: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-008 | API key protection | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-008: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-009 | Model access control | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-009: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-010 | AI sandbox | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-010: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-011 | Human approval | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-011: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-012 | AI output validation | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-012: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-013 | Package signature verification | Güvenlik sorumlusu | R8 | §19, §36–37 | VT-SEC-013: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-014 | Dependency vulnerability scanning | Güvenlik sorumlusu | R8 | §19, §36–37 | VT-SEC-014: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-015 | Audit logging | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-015: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-016 | Rate limiting | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-016: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-017 | Cost limiting | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-017: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-018 | Model provenance | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-018: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-019 | Generated code provenance | Güvenlik sorumlusu | R4 | §19, §36–37 | VT-SEC-019: R3 generation reddi; R4 kaynak/model/prompt/hash/onay provenance ve eksik kayıt reddi |
| SEC-020 | Secure offline operation | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-020: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-021 | Least privilege | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-021: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-022 | Supply-chain security | Güvenlik sorumlusu | R8 | §19, §36–37 | VT-SEC-022: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-023 | Cache isolation | Güvenlik sorumlusu | R8 | §19, §36–37 | VT-SEC-023: R3 response cache kapalı; R8 tenant/policy/model ayrımı ve çapraz erişim reddi |
| SEC-024 | Secure tool calling | Güvenlik sorumlusu | R7 | §19, §36–37 | VT-SEC-024: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| SEC-025 | AI policy enforcement | Güvenlik sorumlusu | R3 | §19, §36–37 | VT-SEC-025: adversarial test: izinli işlem başarılı, yetkisiz işlem reddedilir ve audit kaydı |
| UX-001 | Tek komutla kurulum | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-001: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-002 | Tek komutla proje oluşturma | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-002: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-003 | Minimal yapılandırma | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-003: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-004 | Açıklayıcı compiler mesajları | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-004: CT-UXQ-01: kod, aralık, açıklama |
| UX-005 | Otomatik düzeltme önerileri | Geliştirici deneyimi | R4 | §20–21, §41–42 | VT-UX-005: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-006 | AI destekli hata açıklamaları | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-006: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-007 | IDE autocomplete | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-007: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-008 | Syntax highlighting | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-008: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-009 | Offline geliştirme | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-009: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-010 | Browser playground | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-010: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-011 | Resmi eğitim dokümanları | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-011: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-012 | Otomatik formatter | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-012: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-013 | Erişilebilirlik | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-013: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-014 | Özelleştirilebilir kısayollar | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-014: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-015 | Mouse ağırlıklı kullanım desteği | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-015: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-016 | Çok dilli hata mesajları | Geliştirici deneyimi | R8 | §20–21, §41–42 | VT-UX-016: CT-UXQ-03: en/tr locale |
| UX-017 | AI destekli refactoring | Geliştirici deneyimi | R4 | §20–21, §41–42 | VT-UX-017: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-018 | AI destekli test üretimi | Geliştirici deneyimi | R4 | §20–21, §41–42 | VT-UX-018: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-019 | AI destekli kod inceleme | Geliştirici deneyimi | R4 | §20–21, §41–42 | VT-UX-019: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |
| UX-020 | AI kullanım maliyetlerinin görüntülenmesi | Geliştirici deneyimi | R3 | §20–21, §41–42 | VT-UX-020: görev testi: belgelenmiş iş akışı tamamlanır, hata anlaşılır biçimde raporlanır |


### 43.1. RTM yönetimi ve MVP eşlemesi

MVP checklist §27 için R1: FR-001–005,007,012–016,018,035,040, AIF-005, MEM/ERR/EXE/SYN/TYP; R2: native AOT ve NFR-001/003–006/009; R3: AIR R3 satırları, UX R3 satırları, AIF-006/007/013, TOOL-001/002 ve LIB temel profil. R1 temel generics TYP-003; FR-008 tam profil R8. R3 test framework ve örnekler §27 teslimatlarıdır. Her checklist maddesi bu kümelerden ilgili test fixture'a bağlanır; QA tekil fixture bağlantısını release öncesi doldurur. AGT-012/013 POST ataması §27.1 ve AIR-037 ile uyumludur. NFR-002 incremental hedefi R8 FR-034 ile doğrulanır. SEC-024 R7; diğer tool-specific güvenlik hükümleri etkinleşene kadar R3'te yasaklı yetenek olarak test edilir.

RTM-001: her yeni normatif ID için source, owner, release, design, test ID ve evidence URI tutulmalıdır. Bu ekin QL/META/COMP/UXQ/QA/LIB/TOOL maddeleri kendi tablolarında doğrudan test eşlemesine sahiptir; önceki eklerin CT/POC bağlantıları §34–40'ta korunur. Evidence durumları NOT-RUN, PASS, FAIL, BLOCKED; mevcut tüm testler NOT-RUN. Tekil VT satırları başlangıç planıdır, test implementasyonu değildir. CT-RTM-01: 230 ana ID'nin benzersizliği, her satırın release ve test alanı, yeni ID'lerin bağlı testleri kontrol edilir. Gerçek stakeholder onayı ve ileri profil acceptance fixture'ları açık kalır.

## 44. Terminoloji, doküman kontrolü ve normatif yazım

| Terim | Resmi anlam |
|---|---|
| Hybrid Intelligence | Deterministik çekirdek ve opsiyonel AI katmanı; Hybrid Programming eski eş anlamlıdır. |
| Binding immutability | let yeniden atamasının yasak olması; nesne derin değişmezliği değildir. |
| Managed memory / GC | Erişilemeyen managed nesnelerin runtime tarafından geri kazanılması; kaynak cleanup değildir. |
| Deterministic cleanup | Scope çıkışında defer ile kaynakların LIFO kapatılması; GC zamanından bağımsız. |
| Safe subset / unsafe | SAFE-001 garantilerinin geçerli olduğu kod / açık güven sınırı. |
| Offline / connected | AI-POL-001 profilleri; offline yalnız açık izinli lokal endpoint. |
| Alias / provider / model | Mantıksal konfigürasyon adı / servis adaptörü / model kimliği. |
| Intent / contract | Onaylı kod üretim tanımı / doğrulanabilir koşul. |
| Reproducible build | BEN-002 koşullarında aynı binary SHA-256. |
| Structured output | Şema ve tip doğrulamasından geçmiş AI çıktısı; factual doğruluk garantisi değil. |
| Panic / Result | Yakalanamayan hata sonlandırması / açık başarı-hata değeri. |
| MVP / release / SRS version | R1–R3 teslimat profili / ürün sürümü / doküman revizyonu. |
| Conformance / acceptance | Normatif davranış uyumu / onaylı teslimat kriteri. |
| MUST / SHOULD / MAY | Zorunlu / gerekçeli sapma / isteğe bağlı; COULD eski MAY. |

DOC-001: requirement cümlesi aktör + tek yükümlülük + koşul + doğrulanabilir sonuç içermelidir. Eski isim listeleri indeks olarak korunur; normatif ayrıntı ilgili profil sözleşmesindedir. Atomik olmayan FR-007 ve AIR-042 ayrı test alt kimliklerine ayrılmıştır. DOC-002: AIR-035/NFR-009 aynı BEN-002; AIR-020/SEC-015 aynı audit davranışı; AIR-015/SEC-010 aynı sandbox kontrolü; AIR-041/NFR-014 aynı streaming yükümlülüğü. Ana ID'ler silinmez, ortak test kullanılır. DOC-003: §1–3, §24, §29, §32 pazarlama/vizyon/planlama içeriğidir, normatif kabul kriteri değildir. “Mümkün olan” contract doğrulaması CTR-001–003 ile sınırlıdır; §15.2 “Evet” yalnız ilgili release ve capability için geçerlidir. CT-DOC-01: reviewer belirsiz ifadeleri, ortak ID bağlantılarını ve normatif kapsamı kontrol eder.

| Doküman kontrol alanı | Değer |
|---|---|
| Yazar | AI destekli taslak hazırlama; gerçek doküman sahibi atanacak |
| Owner / approver | Ürün sahibi — isim ve onay bekleniyor |
| Technical reviewer | Atanacak |
| QA reviewer | Atanacak |
| Onay durumu | Proposed / NOT APPROVED |
| Revizyon tarihi | 30 Kasım 2026 |

| Sürüm | Değişiklik |
|---|---|
| 0.2.0 | AI++ başlangıç SRS, A++ yeniden adlandırma |
| 0.3.0 | 10 kritik bulgu için çözüm taslağı |
| 0.4.0 | 29 yüksek bulgu için çözüm veya doğrulama planı |
| 0.5.0 | Ayrı dosya yayımlanmadı; orta bulgu çalışması 0.6.0 içine birleştirildi |
| 0.6.0 | 25 orta + 6 düşük bulgu, tekil ana ID RTM, kalite ve yönetişim ekleri |
| 0.9.0 | Final Quality Gate Review: 18 yeni bulgu |
| 0.9.1 | 15 metin düzeltmesi; 3 açık blocker; doğrulama bekliyor |

## 45. Risk, kapasite ve lisans yönetişimi

PLAN-002: §29 588.000 USD senaryosu 5 kişi × 24 ay × 4.000 USD = 480.000 USD; %20 overhead 96.000 USD; AI 12.000 USD. 36 aylık aynı varsayım 882.000 USD olur; bu bütçe taahhüdü değildir. Her R1–R10 iş paketi kişi-ay, uzmanlık, bağımlılık ve contingency ile tahmin edilmelidir. CT-PLAN-02: toplam kişi-ay kapasiteyi aşarsa kapsam/takvim yeniden onaylanır. Gerçek ekip ve finansman bilinmiyor.

| Risk ID | §28 risk | İlgili gereksinim / bulgu | Önerilen sorumlu | Kanıt |
|---|---|---|---|---|
| RISK-01 | Dil karmaşıklığı | FR-001, F-39 | Language lead | CT-QA-01 |
| RISK-02 | AI overhead | NFR-007, F-29 | Runtime lead | POC-GC-01 |
| RISK-03 | Hallucination | AIR-046, F-44 | AI lead | CT-QA-05 |
| RISK-04 | Nondeterminism | AIR-035, F-37 | Compiler lead | CT-REPRO-01 |
| RISK-05 | Vendor lock-in | AIR-019, F-32 | AI lead | CT-AI-CAP-01 |
| RISK-06 | Kod sızıntısı | AIR-022, F-21 | Security lead | CT-SEC-THR-01 |
| RISK-07 | Prompt injection | SEC-005, F-38 | Security lead | CT-SEC-THR-01 |
| RISK-08 | AI maliyeti | AIR-018, F-33 | AI lead | CT-AI-COST-01 |
| RISK-09 | Performans | NFR-001–006, F-28–30 | QA lead | BEN-001 |
| RISK-10 | Bellek | FR-015, F-62 | Runtime lead | POC-GC-01 |
| RISK-11 | Kütüphane | FR-022/023, F-24 | Library lead | CT-FFI-03 |
| RISK-12 | Kullanıcı kazanımı | UX-011, F-43 | Product owner | CT-QA-04 |
| RISK-13 | Finansman | F-31/69 | Product owner | CT-PLAN-02 |
| RISK-14 | Marka | F-70 | Legal owner | CT-LIC-01 |
| RISK-15 | Güvenlik | SEC-001–025, F-21 | Security lead | CT-SEC-THR-01 |
| RISK-16 | Platform kapsamı | NFR-027/028, F-65 | Product owner | CT-REL-01 |

LIC-001: Apache 2.0 önerisi onaylanmadan kesin lisans olarak ilan edilmez. Dağıtım öncesi dependency SBOM, SPDX lisans kimlikleri, NOTICE yükümlülükleri ve uyumluluk incelemesi gerekir. Model ağırlıkları ve eğitim veri setleri ayrı lisans değerlendirmesine tabidir. CT-LIC-01: marka AI++, aiplus ve paket adı için ilgili sicil/registry araştırması; lisans envanteri ve hukuk onayı. Araştırma bu revizyonda yapılmamıştır; F-70 doğrulama bekler.

## 46. Orta ve düşük bulgu kapanış matrisi

RESOLVED-IN-DRAFT = doküman çözümü önerildi; PARTIAL = ek spesifikasyon/fixture gerekli; VALIDATION-PENDING = gerçek kanıt/onay gerekli. Hiçbiri bağımsız reviewer tarafından CLOSED olarak onaylanmamıştır.

| Bulgu | Şiddet | Çözüm | Kanıt | Durum |
|---|---|---|---|---|
| F-08 | ORTA | QL-001 | CT-QL-01 | RESOLVED-IN-DRAFT |
| F-09 | ORTA | QL-002 | CT-QL-02 | RESOLVED-IN-DRAFT |
| F-10 | DÜŞÜK | §44 glossary | CT-DOC-01 | RESOLVED-IN-DRAFT |
| F-22 | ORTA | META-001/002 | CT-META-01/02 | RESOLVED-IN-DRAFT |
| F-23 | ORTA | COMP-002 | CT-COMP-02 | RESOLVED-IN-DRAFT |
| F-24 | ORTA | §42 LIB | CT-LIB serisi | PARTIAL |
| F-25 | ORTA | UXQ-002/003 | CT-UXQ-02/03 | RESOLVED-IN-DRAFT |
| F-34 | ORTA | §41.1 | CT-DEP-01 | RESOLVED-IN-DRAFT |
| F-35 | ORTA | §36 SEC-THR + sandbox PoC | CT-SEC-THR-01 | VALIDATION-PENDING |
| F-39 | ORTA | QA-001 | CT-QA-01 | RESOLVED-IN-DRAFT |
| F-40 | ORTA | QA-003 | CT-QA-03 | VALIDATION-PENDING |
| F-41 | ORTA | UXQ-001 | CT-UXQ-01 | RESOLVED-IN-DRAFT |
| F-42 | ORTA | QA-002 | CT-QA-02 | RESOLVED-IN-DRAFT |
| F-43 | ORTA | QA-004 | CT-QA-04 | VALIDATION-PENDING |
| F-44 | ORTA | QA-005 | CT-QA-05 | VALIDATION-PENDING |
| F-45 | ORTA | §43 RTM | CT-RTM-01 | PARTIAL |
| F-48 | ORTA | §43 kaynak rolleri | stakeholder approval | VALIDATION-PENDING |
| F-49 | ORTA | §43 tasarım referansları | architecture review | PARTIAL |
| F-50 | ORTA | §43 release tahsisi | CT-REL-01 | RESOLVED-IN-DRAFT |
| F-51 | ORTA | §42 LIB ID | CT-LIB serisi | RESOLVED-IN-DRAFT |
| F-52 | ORTA | §45 risk kayıtları | risk review | RESOLVED-IN-DRAFT |
| F-53 | DÜŞÜK | §44 revision history | CT-DOC-01 | RESOLVED-IN-DRAFT |
| F-55 | ORTA | QA-006 | CT-FR-007-A/B; CT-AIR-042-A/B | RESOLVED-IN-DRAFT |
| F-56 | ORTA | DOC-001 + profil sözleşmeleri | CT-DOC-01 | PARTIAL |
| F-57 | ORTA | DOC-002 | CT-DOC-01 | RESOLVED-IN-DRAFT |
| F-58 | DÜŞÜK | DOC-003 | CT-DOC-01 | RESOLVED-IN-DRAFT |
| F-59 | DÜŞÜK | §41 ve §44 normatif sözlük | CT-DOC-01 | RESOLVED-IN-DRAFT |
| F-60 | DÜŞÜK | DOC-003 | CT-DOC-01 | RESOLVED-IN-DRAFT |
| F-61 | DÜŞÜK | §44 document control | approval record | RESOLVED-IN-DRAFT |
| F-69 | ORTA | PLAN-002 | CT-PLAN-02 | VALIDATION-PENDING |
| F-70 | ORTA | LIC-001 | CT-LIC-01 | VALIDATION-PENDING |


### 46.1. Güncel gate ve açık işler

70/70 bulgu ele alınmıştır: 10 kritik, 29 yüksek, 25 orta, 6 düşük. Bu sayı kapatılmış bulgu sayısı değildir. Bu revizyondaki 31 bulgunun 20'si doküman çözümü, 4'ü kısmi, 7'si doğrulama bekleyen durumdadır. F-46/47/64 için 230 ana ID tekil RTM eklenmiştir; gerçek stakeholder kaynakları, atomik acceptance fixture'ları ve kanıt bağlantıları tamamlanana kadar PARTIAL kalır. §34 ve §40 önceki durumları tarihsel olarak korur. 12 ADR Proposed durumundadır. Yeni eşikler, locale seçimi, metaprogramming sınırı ve release tahsisleri ürün sahibi onayına tabidir. §42 modül bazlı sözleşme API-level specification yerine geçmez. Tüm 230 kısa indeks ifadesi henüz atomik shall cümlesine dönüştürülmemiştir. Gerçek benchmark, güvenlik testi, compiler conformance, marka ve lisans incelemesi yapılmamıştır. Quality Gate: REVIEW REQUIRED, PASS değil. Sonraki adım v0.9.0 bağımsız review; v1.0.0 yalnız onaylı baseline.


## 47. Final Findings Remediation — v0.9.1

Kaynak SHA-256: `4d473caf0ef657882d6b76a7d83e8f289a7afa96dc0fd5873884e0c918ff8150`. Kaynak review: AIpp_Final_Quality_Gate_v0.9.0.md. Önceki 70 bulgunun statüleri korunur. Bu revizyon onay veya test sonucu değildir.

| Bulgu | Şiddet | Düzeltme / kanıt | Durum |
|---|---|---|---|
| QG-01 | Yüksek | §38 NFR-003 R3; §43 R2; R2 başlangıç, R3 tekrar ölçüm; BEN-001 gate R2/R3. | RESOLVED-IN-DRAFT |
| QG-02 | Yüksek | §35 REL-002 §39; §43 tekil tahsis; Tekil RTM yetkili; grup tablosu tarihsel. | RESOLVED-IN-DRAFT |
| QG-03 | Kritik | §9.9 newline; block grammar; struct/enum başında SEP; Aşağıdaki lexical/grammar düzeltmesi; parser fixture zorunlu. | RESOLVED-IN-DRAFT |
| QG-04 | Kritik | §9.9 record construction yok; FR-007 R1; R1 record constructor ve enum erişimi sözleşmesi eklendi. | RESOLVED-IN-DRAFT |
| QG-05 | Yüksek | §36 AI-CAP sessiz emülasyon yok; structured emülasyon; Açık capability etiketi ve opt-in; unknown reddi. | RESOLVED-IN-DRAFT |
| QG-06 | Yüksek | §43 AIR-005/006 mock integration; Ağ kapalı build ve hash fixture; R1/R2 erken gate. | RESOLVED-IN-DRAFT |
| QG-07 | Yüksek | §41 UXQ-001 en/tr testi; UXQ-003 R8; R3 en zorunlu, R8 en/tr; JSON sabit. | RESOLVED-IN-DRAFT |
| QG-08 | Yüksek | §43 SEC-019 R3; AIR-025 R4; R3 üretim yasak; R4 provenance zorunlu. | RESOLVED-IN-DRAFT |
| QG-09 | Yüksek | §36 R3 cloud; §43 NFR-016 R8; R3 tek request kabul; atomik ledger stress iç test; public concurrency R8. | RESOLVED-IN-DRAFT |
| QG-10 | Yüksek | §42 API imzaları öneri; §43 genel fixture; API ve fixture onayı release giriş şartı; açık blocker. | OPEN-BLOCKER |
| QG-11 | Yüksek | §44 NOT APPROVED; §46 REVIEW REQUIRED; Onay kaydı boş; bağımsız reviewer ve kanıt gerekli. | OPEN-BLOCKER |
| QG-12 | Orta | §0 COULD; §41 MAY; MAY tek canonical terim; eski COULD eş anlamlı. | RESOLVED-IN-DRAFT |
| QG-13 | Yüksek | §43 NFR-020 R8; §36 offline locked R3; R1–R3 yerel bağımlılık hash doğrulaması; registry R8. | RESOLVED-IN-DRAFT |
| QG-14 | Orta | §43 NFR-025 R9; §37 LTS onaysız; R9 bakım planı kararı; süre taahhüdü yok. | RESOLVED-IN-DRAFT |
| QG-15 | Yüksek | §46 230 ID atomik değil; gerçek kaynak yok; RTM ve atomik fixture incelemesi açık; gate geçmez. | OPEN-BLOCKER |
| QG-16 | Yüksek | §9.10 Decimal çekirdek; §42 std.decimal R8; R1 Decimal primitive işlemleri; R8 geniş API; PoC R1 öncesi. | RESOLVED-IN-DRAFT |
| QG-17 | Yüksek | §9.10 tuple/Rune; §9.9 literal yok; Tuple ve Rune literal ileri profil; Rune tipi std.string üzerinden; grammar dışında reddet. | RESOLVED-IN-DRAFT |
| QG-18 | Yüksek | §43 SEC-023 R3; AIR-021 R8; R3 response cache kapalı; R8 tenant/policy/model ayrımı zorunlu. | RESOLVED-IN-DRAFT |

### 47.1. Kritik fixture taslakları (NOT-RUN)

| Test | Girdi / işlem | Beklenen |
|---|---|---|
| CT-SYN-01-A | struct/enum açılışından sonra LF, CRLF, boş satır | Aynı AST |
| CT-SYN-01-B | virgül + newline, trailing separator | Kabul; boş üye yok |
| CT-SYN-01-C | iki alan ayırıcısız | Syntax diagnostic |
| CT-FR-007-A1 | `struct P { x: Int }` ve `let p = P { x: 1 }` main içinde | p.x = 1 |
| CT-FR-007-A2 | eksik, fazla, tekrar eden veya yanlış tipli alan | Compile error |
| CT-FR-007-B1 | `enum E { A, B(Int) }` ve `E.A`, `E.B(1)` | Doğru nominal tip |
| CT-FR-007-B2 | `E.B()` veya `E.B("x")` | Compile error |
| CT-SYN-01-D | `if flag { print("ok") }` | Block; record değil |

### 47.2. Açık blocker ve giriş kriterleri

- QG-10: 45 modülün ilgili release public API imzaları ve fixture manifesti onaylanmalıdır. Henüz tamamlanmadı.
- QG-11: ürün sahibi, teknik reviewer ve QA reviewer atanmalı; tarih, sürüm/hash, karar, istisna ve kanıt bağlantısı kaydedilmelidir. Onay yoktur.
- QG-15: her RTM satırı atomik yükümlülüklere ayrılmalı; gerçek stakeholder kaynağı, test girdisi, beklenen çıktı, fixture yolu ve sonuç bağlantısı doğrulanmalıdır. Genel VT şablonları kanıt değildir.
- GC, LLVM, Decimal ve sandbox PoC sonuçları, kapasite ve ADR onayları ilgili gate öncesinde gereklidir.

Quality Gate: **FAIL / APPROVAL BLOCKED**. 15/18 metin düzeltmesi önerildi, 3/18 açık blocker. Tüm fixture'lar NOT-RUN. Sonraki adım v0.9.2 teknik doğrulama ve bağımsız review; v1.0.0 yalnız onay sonrası.


## 48. Technical Validation & Proof of Concept — v0.9.2

### 48.1. Teknik doğrulama raporu

Kaynak: REQ_v0.9.1.md, SHA-256 `8c295f132494a81b6acf9fbe4c7cc17f86b0a865047f63d4bdbb0f5a3b764668`. Tarih: 30 Kasım 2026. Bu çalışma bağımsız ürün sertifikasyonu değildir.

### Ortam

Linux-6.18.57-x86_64-with-glibc2.41; AMD EPYC 9V74 80-Core Processor; clang version 17.0.0 (https://github.com/swiftlang/llvm-project.git 10999b6d034fe318f3d56c83bddb6572593a8bb0). Rust/Cargo yok; referans Ryzen sistemi yok. Ağın tüm build boyunca kapalı olduğu doğrulanmadı. C/C++ ve Python prototipleri gerçek AI++ compiler değildir.

| Test | Gerçek sonuç | Ürün gate |
|---|---|---|
| POC-GC-01 | 30 çevrim, 6 milyon erişilemez nesne; köklü döngü korundu, son toplamada heap boş. CPU pause median 1.385 ms, p95 1.721 ms, max 4.013 ms; RSS 6784 KiB; binary 16560 B | PARTIAL: tek edge/root, stack metadata ve FFI yok |
| POC-LLVM-01 | LLVM IR → native Hello; 5 warm-up + 30 ölçüm, median 43.69 ms, p95 56.68 ms; stripped 14384 B, RSS 384 KiB | PARTIAL: AI++ frontend/runtime yok, referans donanım değil |
| POC-TYP-01 | C++ int/double specialization, iki sembol; 109.60 ms, 16072 B | PARTIAL: Rust/AI++ inference ve büyüme eğrisi yok |
| POC-DEC-01 | Python decimal context, 8/8 seçilmiş vaka | PARTIAL: tam corpus, panic ve Float conversion yok |
| POC-ISO-01 | unshare -Urn başarılı; TEST-NET bağlantısı ENETUNREACH; /etc/passwd okunabilir | FAIL: ağ namespace tek başına dosya izolasyonu sağlamıyor |
| CT-SYN-01 | A/B/C/D sınırlı Lark gramerinde geçti | PARTIAL: tam lexer/AST/EBNF yok |
| CT-FR-007 | A1 syntax parse; A2/B1/B2 çalıştırılmadı | PARTIAL: nominal type checker yok |
| CT-REPRO-01 | iki LLVM binary SHA-256 eşit: `d7f1ac744dd456753ab7b1f4e9511931e6c15c82426b50374385041b241ad720` | PARTIAL: bağımsız temiz dizin, lockfile ve ağ kanıtı yok |

### Bulgular ve aksiyonlar

- VAL-01: Rust/LLVM entegrasyonu ve gerçek NFR-001–006 ölçümleri açık; LLVM ADR Proposed kalır. C benchmark ve incremental/CLI testleri NOT-RUN.
- VAL-02: GC root stack/global/FFI, çok kenarlı graph, safepoint ve wall-clock pause testleri gerekli; ADR-001 Proposed.
- VAL-03: generic inference, invariant type ve specialization büyüme ölçümü gerekli; ADR-002 Proposed.
- VAL-04: Decimal tam corpus ve dil panic entegrasyonu gerekli. Python decimal bir referans oracle adayıdır, seçilmiş runtime kütüphanesi değildir.
- VAL-05: Sandbox dosya izolasyonu başarısız. Untrusted tool execution kapalı kalmalıdır. Mount namespace, allowlist, seccomp/OS broker, secret ve process limitleri negatif testlerle doğrulanmalıdır. Tek ağ adresi testi genel ağ güvenliği kanıtı değildir.
- VAL-06: Tam grammar ve type checker, §47.1 fixture'ları, UTF-8 ve precedence testleri açık.
- QG-10: 45 modülün API-level sözleşmesi henüz tamamlanmadı; QG-15: 230 ID atomik fixture/evidence eşlemesi tamamlanmadı; QG-11: gerçek reviewer/owner/ADR onayı yok. Üçü açık kalır.

### Yeniden çalıştırma

`python validate.py`, `python grammar.py` (Lark gerekli), `unshare -Urn python isolation.py`. Linux, Clang 17, C/C++ linker, nm, GNU time, Python 3 ve Lark gerekir. Ham JSON dosyaları pakette bulunur. GC pause CPU süresidir, wall-clock değildir; OS cache temizlenmedi. Testler yalnız bu ortamın ölçümleridir.

**Gate: FAIL / APPROVAL BLOCKED.** 88 önceki bulgunun resmi kapanışı yok; bu revizyon gerçek ön fizibilite kanıtı ekler. v1.0.0 onayı verilmez.

Önceki NOT-RUN kayıtları tarihsel durumdur; §48 güncel prototip sonuçlarını gösterir. Ürün conformance testleri NOT-RUN kalır.


## 49. Final Specification & Security Hardening — v0.9.3

§49 overrides conflicting earlier release allocations: FR-032 primitive Decimal R1, std.decimal R8. Prior validation history retained. Source SHA-256: 56b955aa22d68d8988ef10142a9d56d6c1aa5c16b9a790c48f26f96f90547a26

# AI++ Standard Library — v0.9.3

Proposed minimum API surface; not implemented. Signatures are interface notation, not guaranteed parsable source. Json, Socket, Response, Channel, Handle, Model, Capabilities are nominal library types requiring representation approval. Error variants below extend the proposed Error catalog; no implicit conversion. All I/O requires explicit capability; handles are explicitly closed, no GC finalizer. Limits apply before allocation and external effects; unsupported profiles return diagnostic at build or typed Unsupported at runtime. Each row specifies one minimum API, not the complete module.

| ID | Module | Profile | Signature | Fixture input | Expected result |
|---|---|---|---|---|---|
| LIB-001 | std.core | R1 | `print(value: String) -> Unit` | hello | stdout hello newline |
| LIB-002 | std.io | R3 | `read_line() -> Result[String?, Error]` | EOF | Ok(none) |
| LIB-003 | std.fs | R8 | `read_text(path: String) -> Result[String, Error]` | missing file | Err(NotFound) |
| LIB-004 | std.os | R8 | `platform() -> String` | Linux x86_64 | linux-x86_64 |
| LIB-005 | std.process | R8 | `run(program: String, args: List[String]) -> Result[Int, Error]` | unapproved program | Err(Denied) |
| LIB-006 | std.collections | R1 | `length[T](items: List[T]) -> Int` | empty list | 0 |
| LIB-007 | std.string | R1 | `byte_length(value: String) -> Int` | é | 2 |
| LIB-008 | std.math | R1 | `abs(value: Int) -> Int` | -3 | 3 |
| LIB-009 | std.decimal | R8 | `parse(value: String) -> Result[Decimal, Error]` | 1.25 | Ok(1.25d) |
| LIB-010 | std.time | R8 | `now_unix_ms() -> Result[Int, Error]` | mock clock 1000 | Ok(1000) |
| LIB-011 | std.regex | R8 | `is_match(pattern: String, text: String) -> Result[Bool, Error]` | a+, aaa | Ok(true) |
| LIB-012 | std.crypto | R8 | `sha256(data: List[Byte]) -> List[Byte]` | empty bytes | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 hex |
| LIB-013 | std.encoding | R3 | `base64_encode(data: List[Byte]) -> String` | ASCII f | Zg== |
| LIB-014 | std.json | R3 | `parse(text: String) -> Result[Json, Error]` | duplicate JSON key | Err(InvalidInput) |
| LIB-015 | std.csv | R8 | `parse(text: String) -> Result[List[List[String]], Error]` | a,b CRLF | [[a,b]] |
| LIB-016 | std.net | R8 | `connect(host: String, port: Int) -> Result[Socket, Error]` | denied host | Err(Denied) |
| LIB-017 | std.http | R8 | `get(url: String) -> Result[Response, Error]` | denied URL | Err(Denied) |
| LIB-018 | std.sync | R8 | `channel[T](capacity: Int) -> Result[Channel[T], Error]` | -1 | Err(InvalidInput) |
| LIB-019 | std.async | R8 | `sleep_ms(duration: Int) -> Result[Unit, Error]` | -1 | Err(InvalidInput) |
| LIB-020 | std.log | R8 | `info(message: String) -> Result[Unit, Error]` | secret marker | redacted audit output |
| LIB-021 | std.test | R3 | `assert_true(value: Bool) -> Unit` | false | test failure |
| LIB-022 | std.compress | R8 | `decompress(data: List[Byte], max_bytes: Int) -> Result[List[Byte], Error]` | output exceeds limit | Err(Limit) |
| LIB-023 | std.ffi | R8 | `close(handle: Handle) -> Result[Unit, Error]` | already closed | Err(InvalidHandle) |
| LIB-024 | std.security | R8 | `check(action: String, resource: String) -> Result[Unit, Error]` | unlisted action | Err(Denied) |
| LIB-025 | std.ai | R3 | `ask(prompt: String) -> Result[String, Error]` | mock response hello | Ok(hello) |
| LIB-026 | std.ai.models | R3 | `resolve(alias: String) -> Result[Model, Error]` | unknown alias | Err(NotFound) |
| LIB-027 | std.ai.providers | R3 | `capabilities(alias: String) -> Result[Capabilities, Error]` | unknown capability | unknown status |
| LIB-028 | std.ai.prompt | R3 | `render(template: String, values: Map[String,String]) -> Result[String, Error]` | missing key | Err(InvalidInput) |
| LIB-029 | std.ai.agent | R7 | `run(goal: String, max_steps: Int) -> Result[String, Error]` | 0 steps | Err(Limit) |
| LIB-030 | std.ai.tools | R7 | `call(name: String, input: Json) -> Result[Json, Error]` | unapproved tool | Err(Denied) |
| LIB-031 | std.ai.memory | R7 | `get(key: String) -> Result[String?, Error]` | missing key | Ok(none) |
| LIB-032 | std.ai.context | R7 | `truncate(text: String, max_tokens: Int) -> Result[String, Error]` | negative limit | Err(InvalidInput) |
| LIB-033 | std.ai.embedding | R8 | `embed(text: String) -> Result[List[Float64], Error]` | unsupported model | Err(Unsupported) |
| LIB-034 | std.ai.vector | R8 | `cosine(a: List[Float64], b: List[Float64]) -> Result[Float64, Error]` | zero vector | Err(InvalidInput) |
| LIB-035 | std.ai.rag | R8 | `retrieve(query: String, limit: Int) -> Result[List[String], Error]` | negative limit | Err(InvalidInput) |
| LIB-036 | std.ai.vision | POST | `analyze(image: List[Byte]) -> Result[String, Error]` | unsupported model | Err(Unsupported) |
| LIB-037 | std.ai.audio | POST | `transcribe(audio: List[Byte]) -> Result[String, Error]` | unsupported model | Err(Unsupported) |
| LIB-038 | std.ai.cache | R8 | `get(key: String) -> Result[String?, Error]` | different tenant | Err(Denied) |
| LIB-039 | std.ai.security | R3 | `check_upload(data: String) -> Result[Unit, Error]` | upload disabled | Err(Denied) |
| LIB-040 | std.ai.eval | R8 | `exact_match(actual: String, expected: String) -> Bool` | a,b | false |
| LIB-041 | std.ai.test | R3 | `mock_response(text: String) -> Result[Unit, Error]` | hello | next mock response hello |
| LIB-042 | std.ai.cost | R3 | `remaining_usd() -> Result[Decimal, Error]` | budget 0 | Ok(0d) |
| LIB-043 | std.ai.mcp | R8 | `list_tools(endpoint: String) -> Result[List[String], Error]` | denied endpoint | Err(Denied) |
| LIB-044 | std.ai.workflow | R7 | `run(name: String, input: Json) -> Result[Json, Error]` | unknown workflow | Err(NotFound) |
| LIB-045 | std.ai.guard | R3 | `validate(value: Json, schema: Json) -> Result[Unit, Error]` | missing required field | Err(InvalidOutput) |

# Security Hardening v0.9.3

## Normative proposed production profile
- SH-001: Broker denies by default; authorization binds principal, canonical resource, operation, expiry and request ID. Recheck immediately before effect; model output cannot grant permission.
- SH-002: Native tool launch requires dedicated unprivileged identity, isolated mount/user/PID/network namespaces, minimal read-only root, bounded writable scratch, no host secrets, no inherited descriptors except explicitly brokered pipes, no host /proc or devices. Drop capabilities, set no_new_privs, architecture-checked seccomp allowlist, deny mount/ptrace/namespace creation. No fallback to unsandboxed launch.
- SH-003: Network default none; permitted requests use broker with DNS/IP validation, redirect reauthorization, TLS validation, response size and time limits. Block metadata/private addresses unless explicit separate policy permits.
- SH-004: Apply cgroup v2 CPU/memory/pids limits, wall deadline and output quota before launch; terminate entire process group/cgroup on timeout. If controls unavailable refuse launch.
- SH-005: Filesystem broker uses descriptor-relative resolution with no symlink escape and no race-prone check-then-open; immutable input snapshot; atomic approved output commit. Reject traversal, device nodes and unexpected hardlinks.
- SH-006: Audit request ID, principal, policy version, decision, tool hash, resource class and outcome; redact secrets; append-only protected storage. No raw prompt by default.
- SH-007: R3 native tool execution disabled; R7 enable only after independent adversarial review and all SH tests pass. Existing AI provider calls remain subject to AI-POL-001.

## Test matrix
| Test | Expected | Status |
|---|---|---|
| SH-T01 host /etc/passwd read | denied | PASS limited probe |
| SH-T02 scratch write | allowed | PASS limited probe |
| SH-T03 socket syscall | EPERM | PASS limited probe |
| SH-T04 symlink/hardlink race | denied | NOT-RUN |
| SH-T05 inherited descriptor | absent | NOT-RUN |
| SH-T06 capability escape / mount / ptrace | denied | NOT-RUN |
| SH-T07 cgroup exhaustion and deadline | entire workload terminated | NOT-RUN |
| SH-T08 DNS/redirect/SSRF | denied by policy | NOT-RUN |
| SH-T09 audit secret redaction | no secret | NOT-RUN |
| SH-T10 broker approval replay | denied | NOT-RUN |

Probe uses static trusted C executable, disposable chroot and namespaces, socket-only seccomp deny filter. It is NOT a production sandbox: no capability drop, full syscall allowlist, descriptor cleanup, resource enforcement or adversarial workload. Do not run untrusted programs with it. VAL-05 improves from FAIL to PARTIAL, production gate remains blocked.

# Approval record — v0.9.3

All decisions remain Proposed. No signatures or stakeholder identities supplied.

| Role | Name | Decision | Date | Evidence hash |
|---|---|---|---|---|
| Product owner | Pending | Pending | — | — |
| Independent technical reviewer | Pending | Pending | — | — |
| QA reviewer | Pending | Pending | — | — |
| Security reviewer | Pending | Pending | — | — |

ADR-001–012 require individual accept/reject/defer records with rationale, alternatives, evidence and risk owner. QG-11 remains open. No v1.0.0 approval without explicit decisions.

### 49.1 Gate

QG-10 PARTIAL: 45 minimum signatures and fixtures proposed; complete API/type contracts not yet approved. QG-15 PARTIAL: 230 existing RTM rows exported with source and evidence status; atomic rewrite and executable fixtures not complete. QG-11 OPEN. VAL-05 PARTIAL: three limited tests passed; production isolation not proven. All earlier product conformance gaps remain. Gate APPROVAL BLOCKED.


## 50. Atomic Requirements & Conformance Test Suite — v0.9.4

Kaynak SHA-256: d7a8c34dca4c69778c5d4f5137847d610d903eb65ec14949481262779eb92705

### 50.1. Normatif ayrıştırma ve test sözleşmesi

ATOMIC_RTM.csv 230 ana ID'yi korur: 20 DC tasarım incelemesi ve 210 ürün ana ID'si için 424 önerilen alt yükümlülük. A/B pozitif ve negatif davranışları ayrı kaydeder; FR-007 ve AIR-042 ek alt senaryolar içerir. Alt kimlikler önceki ana ID'leri değiştirmez. Çelişki halinde onaylı profil sözleşmesi üstündür; önerilen yeni oracle ürün sahibi ve teknik reviewer onayı gerektirir. Birden fazla sonuç içeren alt kayıtlar, belirsiz hata kodları ve ileri profil API'leri ayrıca ayrıştırılmalıdır.

CTS-001: Her onaylı atomik yükümlülük için test girdisi, önkoşul, tek gözlenebilir sonuç, release, test ID, kanıt ve sorumlu kaydedilmelidir. CTS-002: Ürün PASS yalnız gerçek compiler/runtime üzerinde oracle ile karşılaştırılan sonuç ve ortam kaydı varsa verilir. Prototip PASS ürün PASS değildir. CTS-003: Negatif testte crash, timeout veya altyapı hatası beklenen diagnostic yerine geçmez. CTS-004: Release gate yalnız etkin profilin zorunlu testlerini ve bağımlılıklarını değerlendirir; ileri profil NOT-RUN açıkça belirtilir.

### 50.2. Paket ve sonuçlar

| Artefakt | Kapsam | Durum |
|---|---|---|
| ATOMIC_RTM.csv | 444 kayıt (20 ilke, 424 alt yükümlülük) | Proposed |
| fixtures.json | 479 senaryo (424 ürün, 45 LIB, 10 SH) | NOT-RUN |
| source_manifest.json + source/ | 14 somut kaynak fixture | NOT-RUN |
| validate_suite.py | 10 yapısal kontrol | 10/10 PASS |
| run_source.py | Gelecekteki compiler adapter için runner | Adapter gerekli |
| sandbox_retest.txt | v0.9.3 güvenilir C probe tekrarı | 3/3 sınırlı PASS |

### 50.3. Gate

QG-15 PARTIAL: 230 ana ID kapsamı yapısal olarak doğrulandı; tam atomiklik, somut oracle ve executable fixture kapsamı henüz doğrulanmadı. QG-10 PARTIAL: minimum API taslağı korunur. QG-11 OPEN: onaylar yok. VAL-05 PARTIAL: üç sınırlı sandbox kontrolü tekrar başarılı; SH-T04–10 NOT-RUN. Ürün conformance 0 çalıştırma. APPROVAL BLOCKED.


## 51. Requirements Baseline Release Candidate — v1.0.0-rc.1

Kaynak SHA-256: `8b1c4e9ee8de4c0a04706659b118fee24b3546afb1245690f06d73a4f4e2d290`. Önceki sürüm 0.9.4. Bu RC onaylanmış baseline değildir.

### 51.1. Doküman otoritesi
Ana REQ tek normatif adaydır; modüler dosyalar kaynak görünümleridir. §9.9–9.12, §10.3, §11.1, §17.1–17.3 ve §34–50 önceki genel örnekleri sınırlar. §51 yalnız yönetişim ve açık kararları düzenler. Aynı düzeyde çelişki varsa karar kaydı olmadan uygulama yapılmaz. RTM ve API taslakları normatif profilin yerine geçmez.

### 51.2. Ayrı kalite kapıları (öneri)
- B0 RC paket bütünlüğü: kaynak hash, dosya manifesti, RTM yapısal kontrolü.
- B1 baseline onayı: ürün sahibi, bağımsız teknik, QA ve güvenlik reviewer; R1 kapsamı ve ilgili ADR, atomik kabul kriterleri ve API sözleşmeleri onaylanır. İleri profil eksikleri sahip ve hedef gate ile kaydedilir.
- D1 kontrollü prototip: onaylanmamış kararlar deneysel kalır; production iddiası yoktur.
- P1–P10 ürün release kapıları: REL-002 ve CTS-004; etkin profil zorunlu conformance, performans ve güvenlik kanıtları.

### 51.3. Açık kararlar
QG-10 minimum API taslağı; QG-11 onay yok; QG-15 atomiklik ve oracle eksik; VAL-05 üç sınırlı PASS, yedi NOT-RUN. Decimal §35.2 R8 ile §47 QG-16 R1 tahsisi çelişir: R1 primitive önerisi veya R8 erteleme ürün sahibi ve teknik reviewer kararı bekler; RTM ve fixture birlikte güncellenir. Güvenilmeyen native tool execution kapalı kalır.

Baseline: APPROVAL BLOCKED. Ürün conformance: NOT-RUN. 12 ADR Proposed.
