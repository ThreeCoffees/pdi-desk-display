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

Wyświetlacze biurkowe/naścienne są częstymi projektami zarówno hobbyistów, jak i firm. #todo[okropne zdanie] Chcielibyśmy przytoczyć dwa przykładowe produkty, które zasługują na szczególną uwagę ze względu na popularność lub podobieństwo w założeniach, realizacji i zastosowanej technologii.

Urządzenia firmy TRMNL (https://trmnl.com) oferują bogaty i złożony ekosystem aplikacji dla swoich wyświetlaczy e-papierowych. Repozytorium wtyczek pozwala użytkownikom w prosty sposób rozszerzyć funkcjonalność swojego panelu sterowania i dostosować produkt pod ich potrzeby. Repozytorium TRMNL jest otwarte i z ekosystemu mogą korzystać inne urządzenia. 

#todo[
#figure([zdj],
  caption: [Zdjęcie promocyjne TRMNL]
)
]

Innym produktem bardzo zbliżonym do naszego jest wyświetlacz xiao firmy Seeed Studio. Również korzysta z wyświetlacza e-papierowego, oraz sterowany jest mikrokontrolerem ESP32 w modelu ESP32C3U. Seeed Studio oferuje bogaty wachlarz funkcjonalności dzięki kompatybilności z TRMNL oraz Home Assistant, frameworkiem do sterowania systemami IoT typu _smart home_.

#todo[- https://wiki.seeedstudio.com/xiao_075inch_epaper_panel/]

#todo[
#figure([zdj],
  caption: [Zdjęcie promocyjne panelu e-papierowego Seeed Studio]
)
]

Nasz projekt ma oferować jakościowo podobną funkcjonalność co wyżej wymienione, ale na zdecydowanie mniejszą skalę. Nie planujemy kompatybilności z zewnętrznymi ekosystemami poza kanałami wiadomości z sieci Internet i API pogodowym, i nie planujemy interfejsu dostosowywania funkcjonalności skierowanego do użytkowników nietechnicznych. Urządzenie nie będzie służyć ogólnemu przeznaczeniu.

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

W celu zamontowania mikrokontrolera, układów sterowania nim oraz wyświetlacza potrzebna była płytka prototypowa typu breadboard oraz kompatybilne przewody prototypowe.

Za układ sterowania służy para przycisków wbudowanych w mikrokontroler (przyciski RESET oraz jeden przycisk programowalny) oraz trzy zewnętrzne przyciski nawigowania po interfejsie wyświetlacza.

Ze względu na niską cenę i dużą wytrzymałość, wybrane zostały przyciski bistabilne #todo[o nazwie nazwa przycisku], których bistabilność zignorowano programowo. Obsługuje się je jak zwykłe przyciski.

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

#todo[]
- USB 

- Bluetooth 

- Do konfiguracji został wybrany *Access Point (AP) WiFi*. Wybór mikrokontrolera był podyktowany m.in. właśnie możliwością eksponowania własnej sieci WiFi. Ponadto upraszcza architekturę projektu, ponieważ połączenie jako klient WiFi jest również wymaganiem już po zakończonej konfiguracji. 

Do połączenia na warstwie aplikacji rozważyliśmy dwa protokoły. TELNET rozpatrzony został pod kątem prostoty w założeniach. Pokrywa prostą potrzebę bezprzewodowego sterowania jako abstrakcyjna implementacja dalekopisu, jednak _poprawne_ skonfigurowanie TELNET-u jest trudne i nieoczywiste, zwłaszcza w kontraście do zastosowanego protokołu HTTP. HTTP jest co prawda bardziej rozbudowany, ale jest powszechniej stosowany i jest dostępny w szerokim wachlarzu bibliotek. Wiedza instytucjonalna związana z HTTP jest ogromna ze względu na powszechność stosowania w wielu zastosowaniach sieciowych, innych niż symulowanie dalekopisu, przede wszystkim w całej infrastrukturze Internetowej. Ponadto konieczność połączenia z siecią WWW i tak wymaga ustawienia klienta HTTP, więc użycie tej samej technologii również jako serwer upraszcza architekturę rozwiązania, pomimo związanego narzutu. 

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

Strona konfiguracyjna jest zbudowana w technologii Webowej z użyciem języków HTML, CSS oraz JavaScript. Zw względu na ograniczenia środowiska wbudowanego, cała strona jest oprogramowana w jednym pliku - arkusze CSS oraz skrypty JavaScript powinny być umieszczone jako znaczniki wewnątrz pliku HTML verbatim, a nie jako odnośniki do osobnych plików - w systemie nie ma bowiem z założenia dostępnego systemu plików. Zdecydowanie prostszym rozwiązaniem jest włożyć całą treść do przesłania w jeden bufor znaków, niż rozbijać go na części. Stworzenie odwzorowania ścieżki URL do bufora niebędącego plikiem jest zbędne, jeśli można wysłać wszystkie zasoby jednym zapytaniem na standardowy port HTTP, bez koniecznośći dociągania zasobów. To rozwiązanie pogarsza utrzymywalność kodu źródłowego - konieczne staje się manualne utrzymywanie zgodności arkuszy stylów oraz skryptów pomiędzy plikami stron - jednak w obecnej implementacji strona jest jedna, i nie ma potrzeby dodawania kolejnych. Jeżeli potrzeba by mimo wszystko zaistniała, istnieje możliwość automatycznego uzupełniania zawartości plików HTML po stronie dewelopera, na etapie kompilacji, przed wgraniem obrazu programu na pamięć flash mikrokontrolera.

Głównym zadaniem skryptów JS jest walidacja pól formularzy i zablokowanie możliwości wywołania endpointów płytki w momencie, gdy dane nie są prawidłowe. Walidacja po stronie klienta nie jest autorytatywna i jej obecność nie oznacza, że program mikrokontrolera może zachować się nieprzewidywalnie po otrzymaniu niezwalidowanych danych - mechanizmy języka Rust zapewniają niemalże pewność poprawności implementacji. Walidacja po stronie klienta służy wyłącznie zaoszczędzeniu ograniczonych zasobów mikrokontrolera i cennego czasu z życia użytkownika. Najprostsze przypadki niepoprawnych danych można niskim kosztem i niskim opóźnieniem odfiltrować na maszynie konfigurującej, co zapewnia szybką odpowiedź systemu.

==== Hasło po HTTP?

W formularzu znajduje się pole hasła do routera sieci WiFi. Od razu nasuwa się obawa o naruszenie zasad bezpieczeństwa przez przesyłanie hasła bo nieszyfrowanym połączeniu HTTP. Związane ryzyko uznaliśmy za nieznaczne.

Po pierwsze powierzchnia potencjalnego ataku jest bardzo mała. Połączenie odbywa się w sieci lokalnej płytki, która obsługuje połączenie z jednym klientem jednocześnie #todo[\@source], co zmniejsza liczbę potencjalnie złośliwych urządzeń w sieci. Po drugie, szyfrowanie WPA2 sieci WiFi jest zupełnie wystarczającym zabezpieczeniem dla niewielkiej objętości ruchu sieciowego w fazie konfiguracji.

Ostatecznie i tak inne wymagania projektowe narzuciły stosowanie szyfrowania HTTPS, jednak decyzja ta nie była nijak podyktowana obawami o poufność przesyłanych danych. Połączenie konfiguracyjne odbywa się po HTTP, a narzut związany z szyfrowaniem jest przeznaczony wyłącznie dla połączeń zewnętrznych.

#figure(image("figures/uml-sequence-board-config.png"),
  caption: [Diagram sekwencji konfiguracji i użytkowania płytki] 
)<uml-sekwencja-konfiguracji>

=== DHCP

Połączenie z płytką na tym etapie jest możliwe, ale niewygodne - zwłaszcza z komputera z systemem Windows. Problemem jest brak adresu IP przypisanego do komputera w sieci płytki. Przez pewien czas, podczas rozwoju projektu, sposobem radzenia sobie z tym problemem było manualne przypisanie stałego adresu na komputerze. To rozwiązanie było akceptowalne na komputerze deweloperskim z Linuxem, na którym można łatwo ustawić osobny adres statyczny dla każdej sieci - jednak Windows wymagał każdorazowego wejścia do głęboko zagnieżdżonego menu ustawień, zarówno przy łączeniu się z siecią lokalną płytki, jak i z routerem sieci Internet - żeby _wyłączyć_ adresowanie statyczne. Ten proces uprzykrzał proces rozwoju oprogramowania i nie był akceptowalnym stanem funkcjonalności, więc zaimplementowano na płytce serwer DHCP automatycznie przypisujący adres IPv4 do klientów sieci lokalnej. Wszystkie adresy leżą w podsieci lokalnej 192.168.1 o masce 24-bitowej. @tabela-podsieci zawiera wykaz adresów sieci. Do rezolucji adresów sieci Internet używamy usługi Google public DNS z adresu `8.8.8.8`.

#figure(
  table(
    columns: 2,
    [Adres/przedział adresów IPv4], [Przeznaczenie],
    [192.168.2.1], [AP WiFi],
    [192.168.2.1], [Brama],
    [192.168.2.100- 192.168.2.200], [Pula adresów klientów WiFi],
    [8.8.8.8], [Serwer DNS (Google public DNS)],
  ),
  caption: [Przestrzeń adresowa sieci lokalnej punktu dostępowego płytki]
)<tabela-podsieci>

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
  caption: [Przykładowy meteogram pozyskany z serwisu Meteo ICM, prognoza na dni 6. i 7. grudnia 2026 roku] 
)<przykładowy-meteogram>

Potrzebne było znalezienie innego API pogodowego, preferowalnie darmowego i oferującego meteogramy. Po wstępnym przeglądzie dostępnych rozwiązań odnaleźliśmy serwis utworzony hobbyistycznie, #todo[https://brolly.sh], na którym prognozę pogody dla wybranej lokalizacji geograficznej można wyświetlić w postaci tekstowej o niewielkiej szerokości. Wykres meteogramu jest tam prezentowany jako macierz znaków ASCII, co było obiecującym zamiennikiem meteogramów Meteo ICM. Niestety jednak prezentacja dla człowieka odbiega od prezentacji na poziomie maszynowym - macierz znaków ASCII to artefakt widoku strony HTML, widoczny tylko w przeglądarce internetowej. Odtworzenie macierzy znaków wymagałoby parsowania pliku HTML i symulowania arkusza stylów CSS. Zdecydowanie łatwiej było skonstruować własny meteogram z danych źródłowych.

Za dane źródłowe posłużyło nam API OpenMeteo (to samo, z którego dane pobiera #todo[https://brolly.sh]). OpenMeteo oferuje darmową usługę prognozy pogody dla danej lokalizacji w postaci API REST-owego odpowiadającego w notacji obiektowej JSON. #todo[#chapter-author(leon)]

// = Osiągnięte rezultaty #chapter-author[#adam, #todo[#leon]]

// == Konfiguracja

// == Użycie

// #todo[To jest dobre miejsce na Perypetie Pewnego Monitora.]

= Architektura rozwiązania #chapter-author([#todo[Ktokolwiek]])

== Prognoza pogody

== Wiadomości RSS

=== Pobieranie plików RSS

=== Parsowanie wiadomości

== Interfejs użytkownika
Jednym z najważniejszych założeń tego projektu było udostępnienie prostego, czytelnego oraz wymagającego minimalnej interakcji interfejsu dla użytkownika. Drugim istotnym wymogiem były ograniczenia związane z cechami wyświetlaczy e-papierowych, czyli ograniczona pula kolorów (tylko czarny i biały) oraz długi czas odświeżania, który nie pozwala na płynne animacje.

Te założenia były kluczowe przy projektowaniu nie tylko samej oprawy graficznej ale i całego UX (User experience) naszego projektu. Interfejs musiał być minimalistyczny, bezproblemowo współpracować z wyświetlaczem e-papierowym oraz 
minimalizować frustrację użytkownika.

=== Interakcja użytkownika z urządzeniem
Zanim przystąpiliśmy do zaprojektowania wyglądu interfejsu konieczne było zdefiniowanie dozwolonych interakcji użytkownika z urządzeniem. Ze względu na założenie minimalistyczności rozwiązania zdecydowaliśmy się na zastosowanie fizycznych przycisków zamiast ekranu dotykowego. Dzięki temu użytkownik jest w stanie odczuć wykonywane przez siebie akcje, mimo braku natychmiastowej informacji zwrotnej.

Lista akcji możliwych do wykonania przez użytkownika to:
- zmiana widoku z prognozy pogody na listę wiadomości RSS
- przewijanie w przód
- przewijanie w tył
- odświeżenie informacji

Do mapowania tych akcji rozważaliśmy wykorzystanie przycisków wielofunkcyjnych poprzez wykorzystanie różnych gestów (np. podwójne wciśnięcie przycisku) ale postanowiliśmy zachować prostotę użytkowania oraz zminimalizować możliwe frustracje związane z niepoprawnym odczytaniem gestu zamierzonego przez użytkownika i każdej z wymienionych akcji został przypisany jeden przycisk.

=== Projekt listy wiadomości RSS


Widok listy wiadomości RSS miał kilka propozycji interfejsu. Jednym z pierwszych był widok listy zawierającej tytuły i daty danych wiadomości z możliwością wyboru zaznaczonego elementu, dla którego wyświetlane były dodatkowe informacje. Pełna treść wiadomości była albo zawsze widoczna (@gui-proposition-v1) albo dostępna po wykonaniu przez użytkownika odpowiedniej akcji (@gui-proposition-v2). 

W tych dwóch propozycjach dużą zaletą była liczba wiadomości wyświetlanych na ekranie. Ze względu na to, że nie było konieczne wyświetlanie szczegółów każdego z wyświetlanych elementów zdecydowanie więcej dało się umieścić na ekranie.

Wybiórcze wyświetlania szczegółów miało jednak wadę pod względem ilości interakcji wymaganych od użytkownika w celu przeczytania wiadomości. Jednym z założeń interfejsu była jak najmniejsza ilość interakcji z użytkownikiem. W przypadku tych propozycji przeczytanie wszystkich pobranych wiadomości wymagałoby wielokrotnego korzystania z przycisków przewijania. 

Z tego względu wyżej wymienione propozycje projektu interfejsu zostały odrzucone na rzecz interfejsu wykorzystującego widok kart (@gui-proposition-v3). W tej propozycji interfejsu każdy z elementów wyświetla wszystkie istotne informacje zawsze, bez opcji wyboru pojedynczego elementu. Lista wiadomości jest paginowana, a zmiana obecnie wyświetlanej strony jest możliwa przez akcje przewijania.

Na pojedynczej stronie mieści się kilka kart, więc przeczytanie wszystkich nowych wiadomości jest możliwe przy znacznie mniejszej liczbie wykonanych interakcji. Oprócz tego, przeczytanie kilku najświeższych wiadomości nie wymaga żadnej interakcji od użytkownika.

#figure(
  rect(width: 60%, height: 13cm, stroke: 0.5pt)[#align(center + horizon)[Rysunek]],
  caption: [Projekt 1: Treść wybranej wiadomości widoczna zawsze z dołu ekranu],
) <gui-proposition-v1>

#figure(
  rect(width: 60%, height: 13cm, stroke: 0.5pt)[#align(center + horizon)[Rysunek]],
  caption: [Projekt 2: Treść wybranej wiadomości widoczna po wykonaniu akcji],
) <gui-proposition-v2>

#figure(
  rect(width: 60%, height: 13cm, stroke: 0.5pt)[#align(center + horizon)[Rysunek]],
  caption: [Projekt 3: Treść wszystkich wiadomości widoczna zawsze],
) <gui-proposition-v3>

#figure(
  image("figures/rss-list-implemented.png", height: 13cm),
  caption: [Zaimplementowany projekt nr. 3 listy wiadomości RSS],
) <gui-rss-implemented>

=== Projekt widoku prognozy pogody
Widok prognozy pogody nie wymagał interakcji z użytkownikiem, tak jak widok listy wiadomości RSS, co znacząco uprościło proces projektowania jego interfejsu. Najważniejsze było znalezienie sposobu na przedstawienie danych pogodowych w sposób czytelny przy ograniczonej gamie kolorystycznej oraz z góry narzuconym rozmiarze ekranu 480 x 800 pikseli.

Najważniejsze informacje, które należało zawrzeć na meteogramie to temperatura powietrza oraz opady. To one są najbardziej istotne w kontekście codziennego użytkowania, ponieważ najbardziej wpływają na między innymi wybór odzieży. Na naszym meteogramie oprócz tych danych ukazana też została prędkość wiatru, ze względu na jej istotność w kontekście zarówno odczuwalnej temperatury, jak i jej wpływu na niektóre hobby takie jak np. żeglarstwo.

W API OpenMeteo dostępne były również informacje dotyczące kodów WMO (World Meteorological Organization), które w dwucyfrowych liczbach przedstawiają ogólny opis pogody. Wybrane kody przedstawione są na @wmo-codes. Kody WMO można pogrupować według kilku kategorii (np. 45-48 opisują mgłę, a 71-77 opady śniegu), ale ich dokładne znaczenie jest ściśle powiązane z danym kodem. Ze względu na duży trud z przedstawieniem tych informacji przy braku kolorów oraz ograniczonej rozdzielczości postanowiliśmy ominąć je na meteogramie.

#figure(
  rect(width: 60%, height: 5cm, stroke: 0.5pt)[#align(center + horizon)[Rysunek]],
  caption: [Wybrane kody WMO z ich znaczeniami],
) <wmo-codes>

Ostatnim kluczowym elementem meteogramu był wybór zakresu godzin na nim widocznych. O ile widok prognozy dla całego tygodnia byłby najbardziej przydatny, to ze względu na ograniczoną rozdzielczość wyświetlacza konieczne było zawężenie przedziału do 24 godzin. Aby przy tak ograniczonym zakresie nadal zapewnić istotne dla użytkownika informacje zamiast zastosować zakres od północy do północy zakres godzin rozpoczyna się 3 godziny przed czasem obecnym. Pozwala to zarówno na pozyskanie informacji o dniu obecnym, jak i o dniu następnym w przypadku skorzystania z wyświetlacza wieczorem.

Końcową wersję meteogramu zawierającą informacje o temperaturze, opadach oraz prędkości wiatru przedstawia @gui-weather-implemented.

#figure(
  image("figures/meteogram-implemented.png", height: 13cm),
  caption: [Zaimplementowany projekt meteogramu],
) <gui-weather-implemented>

== Wyświetlacz e-papierowy #chapter-author([#todo[#leon]])

== Bufor ekranu
Najważniejszymi ograniczeniami towarzyszącymi nam przy implementacji bufora ekranu była ilość dostępnej pamięci RAM. Wykorzystana przez nas płytka posiada zaledwie około 400 KB, co jest znaczącym ograniczeniem szczególnie przy tego typu buforach. Przy zastosowaniu kodowania jeden bit na piksel, odpowiadającego kodowaniu oczekiwanemu przez wyświetlacz e-papierowy, rozmiar jednego takiego bufora dla wyświetlacza 800 x 480 pikseli wynosił 48 KB. Jeden bufor stanowi więc 12% całej dostępnej pamięci RAM. Dodatkowo, wyświetlacz e-papierowy wymaga dostarczenia dwóch wersji tego bufora: nową oraz poprzednio wyświetlaną. Minimalne wymagane zużycie pamięci łącznie wynosi 96 KB, czyli 24% całej dostępnej pamięci płytki. Z tego względu absolutnie niedozwolone jest przechowywanie dodatkowych kopii tego bufora. Wszystkie elementy rozwiązania muszą operować na tym samym obszarze pamięci.


#todo[Blokady]

#todo[Implementacja draw target]

== Podgląd wyświetlacza urządzenia
Podczas pracy jednym z kluczowych elementów okazało się umożliwienie podglądu wyświetlacza urządzenia. Dodanie takiej możliwości było niezbędne zarówno w celu przyspieszenia pracy jak i udostępnienia niezbędnych do rozwiązywania problemów z wyświetlaczem informacji na temat jego stanu. Dzięki możliwości podejrzenia oczekiwanego wyglądu wyświetlacza możliwe stało się odseparowanie problemów z zachowaniem samego wyświetlacza e-papierowego od zachowania biblioteki odpowiedzialnej za przygotowywanie bufora ekranu.

Podgląd wyświetlacza był docelowo narzędziem deweloperskim, a nie elementem końcowego, dopracowanego i intuicyjnego interfejsu użytkownika. Miał umożliwić szybki wgląd do obecnie wyświetlanego bufora ekranu. Ze względu na to jego najważniejszymi cechami miały być przede wszystkim szybkość działania, prostota i szybkość implementacji oraz ograniczone zużycie zasobów płytki, zarówno pamięci RAM, jak i pamięci Flash. Dodatkowo, powinien on był zapewnić możliwość pracy nad interfejsem graficznym bez wykorzystania płytki, w celu umożliwienia współbieżnej pracy nad interfejsem bez ograniczenia związanego z lokalizacją oraz przyspieszenia testowania poprzez ominięcie czasu potrzebnego na wgranie skompilowanego programu na płytkę.

W celu osiągnięcia tych założeń implementacja podglądu została podzielona na dwa współpracujące ze sobą elementy.

Pierwszym z nich było udostępnienie obecnie wyświetlanego bufora z płytki poprzez interfejs HTTP. W dowolnym momencie pracy naszego urządzenia, dowolne urządzenie zewnętrzne podłączone do sieci poprzez AP (tej samej, która używana jest do konfiguracji) może wystawić zapytanie GET o zawartość bufora ekranu. Otrzymana odpowiedź jest strumieniem bajtów, które stanowią ten bufor. Ze względu na brak jakiejkolwiek logiki dotyczącej wyświetlania tych danych narzut pracy na płytce jest minimalny. Jednyne wykonywanie zadanie to zabezpieczenie stanu bufora przed zmianą przez inne wątki oraz wysłanie całej jego zawartości. Dodatkowo, poprzez wykorzystanie już istniejącej infrastruktury sieciowej naszej aplikacji ilość pracy koniecznej do wykonania implementacji tego elementu była minimalna.

Zapewnienie wglądu do bufora ekranu bez konieczności wgrywania programu na płytkę zostało wykonane w analogiczny sposób. W testowych przykładach biblioteki odpowiedzialnej za interfejs graficzny zaimplementowany został prosty serwer HTTP udostępniający zawartość bufora ekranu w tym samym formacie, co jego odpowiednik na płytce. Dostęp do buforu z płytki oraz do buforu z testów uruchamianych na komputerze jest możliwy przez ten sam interfejs.

Wadą takiego rozwiązania była jednak nieczytelność otrzymywanych danych. O ile podgląd był możliwy, tak na pierwszy rzut oka trudno było rozpoznać błędy w wyświetlaniu interfejsu użytkownika, czy elementy problematyczne pod kątem czytelności, bądź estetyki. 

W tym celu powstał drugi element rozwiązania, czyli mała aplikacja komputerowa służąca do czytelnego wyświetlania otrzymanego po HTTP bufora. Ze względu na wymóg szybkości i prostoty implementacji oraz brak surowych ograniczeń zużycia zasobów na komputerze w przeciwieństwie do zasobów płytki, do utworzenia tego narzędzia wybrany został język Python z biblioteką interfejsu użytkownika TKinter.

Działanie aplikacji jest proste. Na prośbę użytkownika wysyła ona zapytanie HTTP na podany adres, a następnie przedstawia otrzymane bajty w formie graficznej, która jest czytelna dla człowieka. Adres może być wybrany z listy zawierającej domyślny adres płytki oraz adres serwera używanego do testowania interfejsu lokalnie, bez użycia płytki. Może on też być wprowadzony ręcznie w przypadku konieczności przetestowania innych ustawień sieci.

Przykładowe wykorzystanie aplikacji przedstawia @display-viewer-example. W tym przypadku została użyta do podglądu wyświetlania meteogramu dla przykładowych danych bez wykorzystania płytki. Wykorzystanie tego narzędzia znacząco przyspieszyło tempo testowania kodu interfejsu oraz umożliwiło weryfikację zachowania aplikacji mimo braku fizycznego wyświetlacza e-papierowego.

#figure(
  image("figures/display-viewer-example.png", height: 13cm),
  caption: [Przykład działania aplikacji do podglądu zawartości buforu ekranu],
) <display-viewer-example>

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
