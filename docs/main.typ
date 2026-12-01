// Plik z treścią pracy. Szablon znajduje się w osobnym pliku template.typ.
#import "template.typ": thesis, appendix, thesis-bibliography, chapter-author

#let adam = [Adam Matczak]
#let leon = [Leonard Mądzielewski]

#let todo(body) = {
  context {
    let x = here().position().x
    box(width: 0pt, height: 0pt, place(
      top + left,
      dx: 6mm - x, // 6 mm from the left page edge
      dy: -0.85em,
      rect(width: 1mm, height: 2em, fill: red, radius: 1pt),
    ))
  }
  // Inline text
  text(fill: red, weight: "medium")[#body]
}

#show: thesis.with(
  lang: "pl",                      // "pl" lub "en"
  // title: "Tytuł pracy dyplomowej",
  // authors: ("Jan Kowalski",),
  // supervisor: "dr inż. Anna Nowak",
  // faculty: "Wydział Elektroniki, Telekomunikacji i Informatyki",
  // field-of-study: "Informatyka",
  // thesis-type: "engineering",      // "bachelor" | "engineering" | "master"
  // year: 2025,
  title-page: image("StronaTytulowa_197637.pdf", width: 100%),  // strona z portalu Moja PG

  abstract-pl: [
    #todo([
    Streszczenie powinno zawierać określenie problemu naukowego lub praktycznego,
    cel i zakres pracy, zastosowane metody badań, wyniki i najważniejsze wnioski.
    ])
  ],
  // keywords-pl: ("słowo 1", "słowo 2"),
  abstract-en: [
    #todo([
    The abstract should define the problem, the aim and scope of the thesis,
    the research methods, the findings and the most important conclusions.
    ])
  ],
  // keywords-en: ("keyword 1", "keyword 2"),

  symbols: (
    ([ESP32], [rodzina mikrokontrolerów firmy Espressif]),
    ([EPD], [Electrophoretic display - wyświetlacz elektroforetyczny]),
  ),
)


// TODO: Rozdział 1. Wstęp i cel pracy nakreśla problematykę opisaną lub rozwiązywaną w pracy dyplomowej wraz z uzasadnieniem celowości jej realizacji. Podaje cel i ewentualnie tezę (hipotezę). Syntetycznie opisuje dotychczasowe dokonania w danej tematyce, założenia techniczne oraz może zwięźle przedstawić zawartość poszczególnych rozdziałów.
// W przypadku pracy realizowanej przez kilku studentów, przy omawianiu zawartości rozdziałów należy podać ich autorów. Punkty stanowiące element składowy podrozdziału powinny być opracowane przez jednego autora.

= Wstęp i cel pracy #chapter-author(adam)

== Wstęp

Nie jest trudno znaleźć w sklepach internetowych niewielkich wyświetlaczy takich jak ten, który został wytworzony w ramach tego projektu. 
Urządzenia takie są zazwyczaj tworzone z myślą o wąskim przekroju konsumentów w celu spełnienia specyficznych potrzeb, których nie spełniają powszechne urządzenia ogólnego przeznaczenia wyposażone w wyświetlacz i połączenie z siecią Internet, takie jak laptopy, smartfony, komputery stacjonarne, zegarki typu smartwatch, i wiele innych. 
Dla bardziej niszowych zastosowań tworzone są takie urządzenia jak elektroniczne akcesoria ubioru (_wearables_), oraz coraz więcej przeróżnych przedmiotów codziennego użytku wchodzące w skład IoT (_Internet of Things_, Internet Rzeczy). Takim właśnie urządzeniem jest to stworzone w ramach projektu.

== Cel pracy

Przedmiot projektu nie jest rozwiązaniem z gruntu unikalnym ani innowacyjnym. Urządzenia zdolne do udostępniania prognozy pogody i wiadomości są w bardzo powszechnym użytku, a przeciętny użytkownik zapewne posiada kilka różnych komputerów do tego zdolnych. Celem projektu jest stworzenie produktu specjalnego przeznaczenia do czytania prognozy i wiadomości _bez konieczności obsługi_ po dokonaniu wstępnej konfiguracji.

Planowane zadania do wykonania:
- Przegląd rozwiązań technologicznych ze szczególnym uwzględnieniem wyświetlaczy e-papierowych i mikrokontrolera ESP-32.
- Projekt urządzenia i oprogramowania.
- Budowa urządzenia na podstawie wcześniejszego projektu.
- Wytworzenie oprogramowania pobierającego wybrane informacje z użyciem kanałów RSS na mikrokontrolerze.
- Wytworzenie oprogramowania wyświetlającego informacje na wyświetlaczu e-papierowym.
- Wytworzenie aplikacji pozwalającej na konfigurowanie kanałów RSS z których pobierane będą informacje.
- Testy opracowanego rozwiązania.

Osiągnięte zostały #todo([x `out of` 7]) z zamierzonych celów.

// Kolejne rozdziały rozpoczynają się od krótkiego wprowadzenia, po czym szczegółowo charakteryzuje się poszczególne problemy, ich rozwiązanie i obliczenia. Należy zwrócić uwagę, by nie występowały powtórzenia tych samych treści w różnych fragmentach pracy.
= Przegląd technologii #chapter-author(adam)

== Istniejące rozwiązania

#todo[]

- https://trmnl.com/
- https://wiki.seeedstudio.com/xiao_075inch_epaper_panel/

== Mikrokontrolery

#todo[]

=== #todo[ESP32]

== #todo[Wyświetlacze]

#todo[LCD, LED]

=== Papier elektroniczny

Wyświetlacz e-papierowy (e-papier) znacząco różni się od wyświetlaczy LCD i LED. Jego przeznaczeniem jest imitować swoim wyglądem papier z naniesionym tuszem. Pożądane cechy takiego wyświetlacza to m.in. możliwość wyświetlania obrazu bez emitowania własnego światła, możliwość czytania w świetle słonecznym oraz, opcjonalnie, możliwość wyświetlania kolorów innych niż czerń i biel. 

Istnieje wiele technologii wyświetlaczy imitujących papier, jednak projekt skupia się wokół wyświetlacza elektroforetycznego (EPD, Electrophoretic Display). @electrophoretic-display Komórki elektroforetyczne cechują się bistabilnością (w przypadku wyświetlaczy czarno-białych), tj. po odcięciu zasilania od wyświetlacza piksele czarne pozostają czarne, a białe pozostają białe.

==== Budowa i sposób działania komórki EPD

W medium komórki EPD zawieszone są cząsteczki tuszu - białego oraz czarnego w przypadku wyświetlaczy dwukolorowych. Z dwóch stron komórki znajdują się elektrody. Jedna umieszczona jest od strony urządzenia. Druga jest przezroczysta i znajduje się od strony odbiorcy. To, która elektroda jest katodą, a która anodą, zależy od zastosowanego tuszu i tego, w jaki sposób ten przejawia zjawisko elektroforezy. Przykładowy schemat budowy komórki elektroforetycznej o dwóch kolorach przedstawia @electrophoretic-bw-schema.

#figure([#todo([Schemat piksela elektroforetycznego])],
  caption: [Schemat piksela elektroforetycznego]
)<electrophoretic-bw-schema>

Elektroforeza polega na tym, że pod wpływem różnych napięć pomiędzy elektrodami tusz biały i czarny przemieszczają się wewnątrz medium w różnych kierunkach - z dala od, lub w kierunku odbiorcy - przez co przesłaniają się nawzajem. Po usunięciu napięcia w komórce tusz zatrzymuje się w miejscu.

==== Korzystanie z EPD

#todo([Ta sekcja bardziej pasowałaby w rozdziale o implementacji])

== Płytka prototypowa

#todo[
#figure([], 
  caption: [Schemat układu elektronicznego przedmiotu projektu]
)<schemat-układu>
]

#todo[
#figure([], 
  caption: [Zdjęcie przedmiotu projektu]
)<zdjęcie-płytki>
]

== Rust na ESP32 #chapter-author[#todo[#adam]]

#todo[@implrust, probe-rs, embassy, defmt, etc.]

#todo[
#figure([],
  caption: [Wykres zużycia pamięci mikrokontrolera]
)<wykres-zużycia-pamięci>
]

== Stos sieciowy #chapter-author(adam)

=== WiFi i HTTP

Urządzenie łączy się bezprzewodowo na dwa sposoby. Pierwszy stanowi fazę konfiguracji, w której użytkownik łączy się ze swojego komputera lub telefonu i dostosowuje ustawienia płytki. Drugi sposób płytka wykorzystuje autonomicznie, po zakończonej konfiguracji, do pobierania zasobów z sieci Internet. Oba połączenia są bezprzewodowe z użyciem WiFi. Pełną sekwencję konfiguracji i użytkowania przedstawia diagram na @uml-sekwencja-konfiguracji[Rysunku].

Przed konfiguracją płytka nie jest jeszcze połączona z żadną zewnętrzną siecią. Interfejs fizyczny urządzenia nie jest wyposażony w klawiaturę, więc wpisanie doń ustawień bezpośrednio nie jest wykonalne w prosty do użytkowania sposób. Rozsądnym wymaganiem jest to, aby konfiguracja powinna odbywać się za pomocą klawiatury. Rozważone zostały następujące rozwiązania:

- Protokół *TELNET* #todo([jest do niczego i do bani ale za to jest prosty i do bani])
- Bluetooth. #todo([])
- Do konfiguracji został wybrany *Access Point (AP) WiFi*. Wybór mikrokontrolera był podyktowany m.in. właśnie możliwością eksponowania własnej sieci WiFi. Ponadto upraszcza architekturę projektu, ponieważ połączenie jako klient WiFi jest również wymaganiem już po zakończonej konfiguracji. 

Płytka działa jako AP o znanym SSID (`desk_display`) oraz haśle. Użytkownik konfiguruje płytkę używając dowolnego urządzenia wyposażonego w przeglądarkę internetową i możliwość połączenia z WiFi. Po połączeniu urządzenie konfigurujące jest w sieci lokalnej mikrokontrolera. Mikrokontroler ma w niej przypisany na stałe znany adres IP `192.168.2.1`. Na standardowym porcie protokołu HTTP (HyperText Transfer Protocol) o numerze `80` serwuje stronę konfiguracyjną. Zrzut ekranu przeglądarki na stronie konfiguracyjnej znajduje się poniżej (@config-screenshot).

#figure([#todo([Zrzut ekranu strony konfiguracyjnej])],
  caption: [Zrzut ekranu strony konfiguracyjnej],
)<config-screenshot>


W formularzach HTML znajdujących się na stronie można skonfigurować następujące parametry:
#todo([
- taki
- siaki
- i owaki
])

Wypełnione formularze są wysyłane metodą POST protokołu HTTP na mikrokontroler, który w rezultacie aktualizuje swoją konfigurację. Użytkownik może zweryfikować poprawność konfiguracji. Połączenie z WiFi można sprawdzić przyciskiem "Test board's Internet connection". Pozyskiwanie kanałów RSS można sprawdzić #todo([w inny sposób]).

Strona konfiguracyjna jest zbudowana w technologii Webowej z użyciem języków HTML, CSS oraz JavaScript. #todo([])

==== Hasło po HTTP?

W formularzu znajduje się pole hasła do routera sieci WiFi. Od razu nasuwa się obawa o  naruszenie zasad bezpieczeństwa przez przesyłanie hasła bo nieszyfrowanym połączeniu HTTP. Mimo to problem nie został uznany za poważny.

Po pierwsze powierzchnia potencjalnego ataku jest bardzo mała. Połączenie odbywa się w sieci lokalnej płytki, która obsługuje połączenie z jednym klientem jednocześnie #todo[\@source], co eliminuje możliwość podsłuchiwania typu MitM (Man in the Middle). Po drugie, szyfrowanie WPA2 sieci WiFi jest zupełnie wystarczającym zabezpieczeniem dla niewielkiej objętości ruchu sieciowego w fazie konfiguracji.

Ostatecznie i tak inne wymagania projektowe narzuciły stosowanie szyfrowania HTTPS, jednak decyzja ta nie była nijak podyktowana obawami o poufność przesyłanych danych. Połączenie konfiguracyjne odbywa się po HTTP, a narzut związany z szyfrowaniem jest przeznaczony wyłącznie dla połączeń zewnętrznych.

#figure(image("figures/uml-sequence-board-config.png"),
  caption: [Diagram sekwencji konfiguracji i użytkowania płytki] 
)<uml-sekwencja-konfiguracji>

=== DHCP

Połączenie z płytką na tym etapie jest możliwe, ale niewygodne - zwłaszcza z komputera z systemem Windows. Problemem jest brak adresu IP przypisanego do komputera w sieci płytki. Przez pewien czas, podczas rozwoju projektu, sposobem radzenia sobie z tym problemem było manualne przypisanie stałego adresu na komputerze. To rozwiązanie było akceptowalne na komputerze deweloperskim z Linuxem, na którym można łatwo ustawić osobny adres statyczny dla każdej sieci - jednak Windows wymagał każdorazowego wejścia do głęboko zagnieżdżonego menu ustawień, zarówno przy łączeniu się z siecią lokalną płytki, jak i z routerem sieci Internet - żeby _wyłączyć_ adresowanie statyczne. Ten proces uprzykrzał proces rozwoju oprogramowania i nie był akceptowalnym stanem funkcjonalności, więc zaimplementowano na płytce serwer DHCP, automatycznie przypisujący adres IP do klientów AP.

#todo([Jak skonfigurowano DHCP? Jaka jest przestrzeń adresowa dla klienta?])

=== TLS

Tak zbudowane połączenie lokalne jest sprawne i proste w użyciu, czego nie można powiedzieć o połączeniu z Internetem. Co prawda mamy dostęp do serwerów sieci WWW, ale większość z nich odrzuca połączenie ze względu na brak wsparcia dla szyfrowanego połączenia HTTPS, które jest niemalże uniwersalnie wymagane. Tylko nieliczne serwery wciąż używają nieszyfrowanego HTTP, więc koniecznym stało się zastosowanie szyfrowania TLS (Transport Layer Security). Dzięki zaimplemenotwanemu szyfrowaniu, płytka z powodzeniem komunikuje się z serwerami sieci Internet.

== Warstwa aplikacji

Docelowo wyświetlacz miał służyć wyświetlaniu wiadomości zaciągniętych z kanałów RSS oraz prognozy pogody z wybranego API (Application Programming Interface), preferowalnie w postaci meteogramów.

=== RSS

RSS (Really Simple Syndication) jest to format pliku kanałów internetowych (Web Feeds) utrzymywany przez organizację RSS Advisory Board. @rss-board @wikipedia-web-feeds Advisory Board nie jest upoważniony do wystawiania norm formatu RSS, ale oferuje użytkownikom formatu walidator oraz specyfikacje - zarówno w formacie czytelnym dla ludzi, jak i schemat XML. @rss-specification Inne formaty syndykujące to np. Atom oraz pliki JSON (JavaScript Object Notation). @wikipedia-web-feeds

RSS jest niczym innym jak plikiem XML (Extensible Markup Language) (według wyżej wspomnianego schematu) oferowanym pod pewnym adresem URL domeny, której nowości użytkownik chce śledzić. Użytkownik na swoim docelowym urządzeniu (typowo komputerze osobistym lub smartfonie, w tym przypadku na przedmiocie projektu) kolekcjonuje adresy URL interesujących go kanałów, a program do tego przeznaczony, nazywany m.in. czytnikiem kanałów lub agregatorem, periodycznie odpytuje podane domeny o aktualny stan kanału. W ten sposób przebiega _syndykacja_, czyli dystrybuowanie treści kanałów. Typowe agregatory są w stanie wykorzystywać metadane zawarte w kanałach żeby je przetwarzać i wyświetlać w sposób ujednolicony i ciągły dla czytającego, np. sortując wpisy ze wszystkich kanałów w kolejności chronologicznej lub flitrując po tym, czy dany wpis nie został już przeczytany.

Przykładowy kanał RSS znajduje się w załączniku #todo[\@rss-hacker-news] wpisów z  pierwszej strony serwisu Hacker News z dnia 29.11.2026. Każdy wpis ma tytuł, link do artykułu, datę publikacji, opis i komentarz (dwa ostatnie wskazują na forum dyskusyjne dot. załączonego artykułu).

=== API pogodowe

Zamysłem projektu była możliwość wyświetlania prognozy pogody w postaci meteogramu. Meteogram to sposób prezentacji danych pogodowych na wykresie lub arkuszu złożonym z kilku wykresów. Wydruk przykładowego meteogramu z serwisu Meteo ICM Uniwersytetu Warszawskiego znajduje się poniżej na @przykładowy-meteogram[Rysunku]. Na wykresie meteogramu oś pozioma stanowi wymiar czasu, a w osi pionowej zamieszczane są wielkości analogiczne do prognozowanych atrybutów pogody. Konwencjonalnie na wykresach linią ciągłą reprezentowana jest temperatura powietrza, a słupkami pionowymi prognozowane opady. 
#todo([TEN METEOGRAM NIE PROGNOZUJE OPADÓW LOL]) 
#todo([Czy nie lepiej będzie dać meteogram jako załącznik?])

Meteo ICM zezwala na nieodpłatne korzystanie z meteogramów w systemach z małymi ekranami. @meteo-faq W ramach projektu zaplanowane było wykorzystanie meteogramów tego serwisu, jednak podczas migracji ze starego systemu na nowy, ICM zmienił zupełnie architekturę strony internetowej i wyłączył swoje API. Przykrą dla nas wiadomość ogłasza strona api.meteo.pl, którą na stan 29 listopada 2026 widać na zrzucie ekranu z @api-meteo-screenshot[Rysunku]. Data Planowanego ponownego uruchomienia API, początek roku 2027, uniemożliwia zrealizowanie jednego z celów projektu w terminie - przynajmniej za pomocą tej metody. Trzeba było wygenerować własny meteogram z użyciem innego API.

#figure([#image("figures/Screenshot 2026-11-29 at 14-23-14 API.METEO.PL.png")],
  caption: [Zrzut ekranu strony api.meteo.pl w dniu 29 listopada 2026]
)<api-meteo-screenshot>

#figure([#image("attachments/meteogram-meteo-ICM.pdf")],
  caption: [Przykładowy meteogram pozyskany z serwisu Meteo ICM] 
)<przykładowy-meteogram>

Potrzebne było znalezienie innego API pogodowego, preferowalnie darmowego i oferującego meteogramy. #todo([])


= Osiągnięte rezultaty #chapter-author[#adam, #todo[#leon]]
== Konfiguracja
== Użycie

#todo[To jest dobre miejsce na Perypetie Pewnego Monitora.]

= Architektura rozwiązania #chapter-author([#todo[Ktokolwiek]])

== Wyświetlacz e-papierowy #chapter-author([#todo[#leon]])
== Komponent1
== Komponent2

// Podsumowanie opisuje uzyskane efekty i osiągnięcia pracy i/lub wyniki badań w sposób zwięzły i uporządkowany, odnosząc się do celu i założeń pracy oraz osiągnięć opisanych w poszczególnych rozdziałach. Interpretuje się i formułuje wnioski z przeprowadzonych działań. Ponadto w rozdziale tym należy opisać, jakie czynności należy zrealizować, jeśli prace nad tematem byłyby kontynuowane lub co należy poprawić, jeżeli wyniki były niezadowalające.
= Podsumowanie

Treść punktu.

#figure(
  rect(width: 60%, height: 3cm, stroke: 0.5pt)[#align(center + horizon)[Rysunek]],
  caption: [Przykładowy rysunek (podpis pod rysunkiem)],
) <rys-schemat>

== Tytuł podrozdziału

#figure(
  table(
    columns: 3,
    [*Parametr*], [*Jednostka*], [*Wartość*],
    [Częstotliwość], [Hz], [50],
    [Napięcie], [V], [230],
  ),
  caption: [Przykładowa tabela (podpis nad tabelą)],
) <tab-wyniki>

= Podsumowanie #chapter-author([#todo[Ktokolwiek]])

Zwięzły opis uzyskanych efektów odniesiony do celu pracy, wnioski oraz
kierunki dalszych prac.

#set bibliography(title: "Literatura")
#bibliography("sources.bib")

#appendix("Tytuł załącznika")[
  Treść załącznika
]

#appendix("Oświadczenie o użyciu generatywnej sztucznej inteligencji")[
  #todo([])
]

#appendix("Przykładowy kanał RSS: Hacker News front page 29.11.2026")[
  #image("attachments/rss-HN.xml.pdf")
]<rss-hacker-news>
