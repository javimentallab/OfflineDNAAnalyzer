import re
ins=[l.rstrip('\n').split('\t') for l in open('in_2.txt',encoding='utf-8')]
manual={
651:"Ciężki autyzm",652:"Podatność na autyzm 15",653:"Podatność na autyzm 16",654:"Podatność na autyzm 17",655:"Podatność na autyzm 19",656:"Podatność na autyzm 20",
657:"Podatność na autyzm sprzężoną z chromosomem X 1",658:"Podatność na autyzm sprzężoną z chromosomem X 2",659:"Podatność na autyzm sprzężoną z chromosomem X 3",660:"Podatność na autyzm sprzężoną z chromosomem X 4",661:"Podatność na autyzm sprzężoną z chromosomem X 5",
662:"Podatność na autyzm",663:"Zachowania autystyczne",664:"Cechy autystyczne",665:"Zaburzenie ze spektrum autyzmu z izolowanymi umiejętnościami",666:"Choroba autoimmunologiczna",
667:"Wielonarządowa choroba autoimmunologiczna o początku w niemowlęctwie 2",668:"Wielonarządowa choroba autoimmunologiczna o początku w niemowlęctwie 3",
669:"Autoimmunologiczny zespół limfoproliferacyjny typu 1",670:"Autoimmunologiczny zespół limfoproliferacyjny typu 2A",671:"Autoimmunologiczny zespół limfoproliferacyjny z zaburzoną apoptozą",
672:"Autoimmunologiczny zespół wielogruczołowy typu 1 z odwracalną dysplazją przynasadową",673:"Podatność na autoimmunologiczną chorobę tarczycy 3",
674:"Autozapalenie i autoimmunizacja z rozregulowaniem odporności 2",675:"Autozapalenie z zapaleniem stawów i dyskeratozą",676:"Autozapalenie z zapaleniem stawów i zapaleniem naczyń",
677:"Autozapalenie z nawracającą gorączką i rozregulowaniem odporności",678:"Autozapalenie z nawracającą gorączką i powiększeniem węzłów chłonnych",679:"Autozapalenie z zapaleniem naczyń płuc i skóry",
680:"Autozapalenie, rozregulowanie odporności i eozynofilia",681:"Zespół autozapalenia, zapalenia tkanki tłuszczowej i dermatozy, autosomalny dominujący",
682:"Wielonarządowa choroba autozapalna z rozregulowaniem odporności, sprzężona z chromosomem X",683:"Układowa choroba autozapalna z zapaleniem naczyń",
684:"Autozapalna encefalopatia spowodowana haploinsuficjencją PTPN1",685:"Zespół autozapalny z niedoborem odporności",686:"Rodzinny zespół autozapalny podobny do choroby Behçeta",
687:"Rodzinny zespół autozapalny bez niedoboru odporności",688:"Zespół autozapalny z pancytopenią spowodowany niedoborem DNASE2",
710:"Autosomalne dominujące typy nowotworów związane z BARD1",714:"Autosomalne dominujące typy nowotworów związane z BRCA2",
718:"Autosomalna dominująca predyspozycja do nowotworów",721:"Autosomalna dominująca wada rozwojowa kości (osteogenesis imperfecta) związana z COL1A1",
733:"Autosomalna dominująca padaczka",750:"Autosomalna dominująca hipokalcemia 1",751:"Autosomalna dominująca rybia łuska zwykła",754:"Dziedziczenie autosomalne dominujące",
768:"Autosomalne dominujące zaburzenie neurorozwojowe związane z NCKAP1",769:"Autosomalna dominująca miopatia związana z nebuliną",
772:"Autosomalny dominujący niezespołowy niedosłuch",773:"Autosomalny dominujący niezespołowy niedosłuch 69",777:"Autosomalna dominująca predyspozycja do nowotworów związana z PALB2",
785:"Autosomalne dominujące barwnikowe zwyrodnienie siatkówki",793:"Autosomalna dominująca ataksja czuciowa 1",798:"Autosomalna dominująca paraplegia spastyczna typu 9",800:"Autosomalny dominujący zespół z głuchotą",
815:"Autosomalna recesywna agammaglobulinemia 1",816:"Autosomalny recesywny fenotyp związany z AGK",811:"Autosomalna recesywna retinopatia związana z ABCA4",
841:"Autosomalny recesywny złożony niedobór fosforylacji oksydacyjnej 11",846:"Autosomalna recesywna retinopatia związana z CRB1",
850:"Autosomalna recesywna wiotka skóra (cutis laxa) typu 2C",851:"Autosomalna recesywna wiotka skóra (cutis laxa) typu 2D",852:"Autosomalny recesywny zespół Dejerine'a-Sottasa",
854:"Choroba autosomalna recesywna",855:"Autosomalne recesywne zaburzenia wewnątrzkomórkowego metabolizmu kobalaminy",858:"Autosomalna recesywna dystonia reagująca na dopę",
860:"Autosomalna recesywna wrodzona dyskeratoza 4",861:"Autosomalna recesywna choroba Parkinsona o wczesnym początku 6",
884:"Autosomalny recesywny niedosłuch z prawidłowymi cyklami miesiączkowymi",887:"Autosomalna recesywna hipotrichoza z wełnistymi włosami",
891:"Autosomalna recesywna neuropatia związana z IGHMBP2",892:"Dziedziczenie autosomalne recesywne",893:"Autosomalna recesywna izolowana dysplazja paznokci rąk",
896:"Autosomalna recesywna dystrofia mięśniowa obręczowo-kończynowa typu 2W",
914:"Autosomalny recesywny niezespołowy niedosłuch 102",915:"Autosomalny recesywny niezespołowy niedosłuch 124",916:"Autosomalny recesywny niezespołowy niedosłuch 63",917:"Autosomalny recesywny niezespołowy niedosłuch i głuchota",
918:"Autosomalna recesywna niezespołowa polidaktylia pozaosiowa",923:"Autosomalny recesywny albinizm oczny",
924:"Autosomalna recesywna osteopetroza 1",925:"Autosomalna recesywna osteopetroza 2",926:"Autosomalna recesywna osteopetroza 4",927:"Autosomalna recesywna osteopetroza 5",928:"Autosomalna recesywna osteopetroza 8",
944:"Autosomalna recesywna pierwotna osteoartropatia przerostowa",949:"Autosomalne recesywne barwnikowe zwyrodnienie siatkówki",950:"Autosomalne recesywne zaburzenie neurorozwojowe związane z RNU4-2",
956:"Autosomalny recesywny niedosłuch czuciowo-nerwowy",964:"Autosomalny recesywny zespół syndaktylii, wnętrostwa i wad ośrodkowego układu nerwowego",965:"Autosomalne recesywne zespołowe zaburzenie neurorozwojowe",970:"Autosomalna recesywna tytynopatia",
913:"Autosomalne recesywne zaburzenia związane z NMNAT1",
}
out=[]
for i,k in ins:
    n=int(i)
    if n in manual: t=manual[n]
    else:
        m=re.match(r'(?i)autosomal (dominant|recessive) (\S+)-related disorders$',k)
        m2=re.match(r'(?i)autosomal dominant and autosomal recessive (\S+)-related disorders$',k)
        if m2: t="Autosomalne dominujące i recesywne zaburzenia związane z "+m2.group(1)
        elif m: t=("Autosomalne dominujące" if m.group(1).lower()=="dominant" else "Autosomalne recesywne")+" zaburzenia związane z "+m.group(2)
        else: t=None
    if t is None: print("MISSING",i,k)
    out.append(f"{i}|{t}")
open('out_2.txt','w',encoding='utf-8',newline='\n').write("\n".join(out)+"\n")
