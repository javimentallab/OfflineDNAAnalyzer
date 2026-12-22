# Integritetspolicy
*Senast uppdaterad: 22 december 2026*

## 1. Personuppgiftsansvarig

Programmet OfflineDNAAnalyzer (nedan kallat ”Programmet”) distribueras av Javier Comyn Pérez, med hemvist i Madrid (Spanien) (nedan kallad ”Rättighetsinnehavaren”), under utvecklarnamnet javimentallab. Rättighetsinnehavaren är personuppgiftsansvarig för den behandling av personuppgifter som avses i avsnitt 5, och Användaren kan vända sig till honom på jotacomyn@gmail.com.

## 2. Ingen behandling av personuppgifter hos Rättighetsinnehavaren

Programmet körs på Användarens dator. Det har inga användarkonton, ingen reklam, inga analysverktyg, ingen telemetri och inga system för felrapportering. Användarens fil med genetiska data, de filer från andra personer som Användaren öppnar och analysresultaten skickas inte till Rättighetsinnehavaren eller till någon server, och Rättighetsinnehavaren har ingen åtkomst till dem. Behandlingen av dessa uppgifter utförs av Användaren själv på sin dator.

## 3. Anslutningar till internet

Programmet ansluter till internet endast för att:

- **Ladda ner de databaser** som Användaren väljer, från servrarna hos deras respektive innehavare, vilka anges i beskrivningen av varje databas. Bland dessa finns servrarna hos National Center for Biotechnology Information (USA), European Bioinformatics Institute (Storbritannien), Google Cloud Storage, University of Washington, University of California, Santa Cruz och Stanford University.
- **Kontrollera om det finns nya versioner** av dessa databaser, endast när Användaren begär det. Programmet söker inte efter och laddar inte ner något på eget initiativ.

Vid dessa anslutningar tar servrarna emot Användarens IP-adress, begäran om filen och identifieringen ”OfflineDNAAnalyzer” tillsammans med Programmets versionsnummer. De tar aldrig emot genetiska data eller resultat. Operatörerna av dessa servrar, av vilka vissa är belägna utanför Europeiska unionen, behandlar dessa uppgifter enligt sina egna villkor; Rättighetsinnehavaren har ingen åtkomst till dem.

Programmets fönster blockerar alla andra anslutningar. Länkar till externa sidor öppnas endast i Användarens webbläsare när Användaren klickar på dem.

## 4. Uppgifter som lagras på Användarens dator

Programmet lagrar följande i Användarens inställningsmapp: språket, databasmappen, godkännandet av det inledande meddelandet och de valda alternativen. De nedladdade databaserna sparas i den mapp som Användaren väljer.

Om Användaren aktiverar alternativet ”Behåll analysen på den här datorn” sparar Programmet även platsen för de öppnade filerna och analysresultaten, krypterade med ett lösenord som Användaren väljer (Argon2id och XChaCha20-Poly1305), eller okrypterade om Användaren uttryckligen väljer det. Lösenordet sparas ingenstans, och utan det kan den sparade analysen inte återställas. Den sparade analysen raderas när en annan fil öppnas, när den öppna filen stängs eller när alternativet avaktiveras. När alternativet är avaktiverat finns resultaten kvar endast i datorns minne medan Programmet är öppet.

## 5. Kommunikation med Rättighetsinnehavaren

Om Användaren vänder sig till Rättighetsinnehavaren via e-post eller genom ett ärende på GitHub behandlar Rättighetsinnehavaren de uppgifter som Användaren lämnar (namn eller alias, e-postadress och meddelandets innehåll).

I enlighet med kraven i artikel 13 i Europaparlamentets och rådets förordning (EU) 2016/679 av den 27 april 2016 (allmän dataskyddsförordning) lämnas följande information:

- **Ändamål:** att besvara frågan eller ärendet.
- **Rättslig grund:** Användarens samtycke när Användaren vänder sig till Rättighetsinnehavaren (artikel 6.1.a i den allmänna dataskyddsförordningen).
- **Lagringstid:** den kortaste tid som är absolut nödvändig för att besvara frågan; därefter raderas uppgifterna. Ärenden på GitHub är offentliga och regleras av GitHubs villkor.
- **Mottagare:** uppgifterna lämnas inte ut till tredje part, utom när det föreligger en rättslig skyldighet.

Användaren ska i sin kommunikation med Rättighetsinnehavaren inte lämna genetiska uppgifter eller uppgifter om hälsa, eller andra personuppgifter som inte är nödvändiga för att besvara frågan, såsom sin adress eller numret på sin identitetshandling.

## 6. Användarens rättigheter

Användaren kan utöva rätten till tillgång, rättelse, radering, begränsning av behandling, invändning och dataportabilitet, på de villkor som anges i artiklarna 15 till 22 i den allmänna dataskyddsförordningen, genom att vända sig till Rättighetsinnehavaren på jotacomyn@gmail.com. Användaren kan även lämna in ett klagomål till den spanska dataskyddsmyndigheten (Agencia Española de Protección de Datos) (www.aepd.es).

## 7. Kontakt

Frågor som rör denna policy kan riktas till Rättighetsinnehavaren på jotacomyn@gmail.com eller genom ett ärende på https://github.com/javimentallab/OfflineDNAAnalyzer/issues.

## 8. Språk

Denna text har upprättats på spanska. Versionerna på andra språk är översättningar; vid avvikelser mellan den spanska versionen och en översättning har den spanska versionen företräde.
