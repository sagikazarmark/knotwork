# DRAFT — machine-assisted, awaiting native review
# Pacchetti di motivi, lezioni, esercizi, corpus storico e
# schede. Il contenuto dei pacchetti
# (titoli, istruzioni, domande, suggerimenti) viene da i18n/<lingua>/*.ftl di
# ciascun pacchetto.

## Pattern packs

packs-title = Pacchetti di motivi
packs-import = Importa pacchetto…
packs-import-note = Scegli un file .knotpack (o .zip): una cartella di pacchetto di motivi compressa, con pack.json nella radice. Knotwork Studio lo controlla e mostra cosa contiene prima di installare qualcosa. Rimane su questo dispositivo.
packs-imported = Pacchetto di motivi «{ $name }» aggiunto.
packs-import-failed = Questo pacchetto non si può usare: { $msg }
packs-remove = Rimuovi
packs-bundled = Incluso
packs-counts =
    { $templates ->
        [one] { $templates } modello
       *[other] { $templates } modelli
    }, { $lessons ->
        [one] { $lessons } lezione
       *[other] { $lessons } lezioni
    }, { $exercises ->
        [one] { $exercises } esercizio
       *[other] { $exercises } esercizi
    }, { $corpus ->
        [one] { $corpus } voce del corpus
       *[other] { $corpus } voci del corpus
    }
packs-not-kept = Troppo grande per restare dopo la chiusura di Knotwork Studio: importalo di nuovo la prossima volta.
packs-page-note = I pacchetti di motivi sono semplici file. Scegli tu cosa importare ed esporti tu un pacchetto per condividerlo; Knotwork Studio non ha una galleria online e non invia nulla.
packs-source-imported = Importato
packs-no-licence = nessuna licenza
packs-presets =
    { $n ->
        [one] { $n } preimpostazione
       *[other] { $n } preimpostazioni
    }
packs-shadows =
    { $n ->
        [one] Sostituisce un elemento caricato prima: { $ids }
       *[other] Sostituisce { $n } elementi caricati prima: { $ids }
    }
packs-integrity-verified = Sigillato: i file sono integri.
packs-integrity-unsealed = Non sigillato (compresso a mano).
packs-integrity-mismatch = I file sono cambiati dopo la creazione del pacchetto.
packs-enabled = Usa questo pacchetto
packs-export = Esporta .knotpack…
packs-exported = Pacchetto { $name } esportato.
packs-preview-label = Controllo del pacchetto
packs-preview-title = Controlla «{ $name }» prima di installarlo
packs-preview-meta = { $id } { $version } · Licenza: { $licence }
packs-preview-replaces = Sostituisce la versione installata { $version }.
packs-preview-ok = Nessun problema trovato.
packs-preview-errors =
    { $n ->
        [one] Un errore: questo pacchetto non può essere installato.
       *[other] { $n } errori: questo pacchetto non può essere installato.
    }
packs-preview-warnings =
    { $n ->
        [one] Un avviso.
       *[other] { $n } avvisi.
    }
packs-preview-shadows =
    { $n ->
        [one] Sostituisce un elemento già caricato:
       *[other] Sostituisce { $n } elementi già caricati:
    }
packs-install = Installa
packs-cancel = Annulla
packs-make-title = Salva il mio lavoro come pacchetto
packs-make-note = Mette il disegno aperto (con le sue capsule) come modello, il suo stile come preimpostazione e i tuoi materiali calibrati in un unico file .knotpack sigillato, da conservare o condividere.
packs-make-id = ID del pacchetto (fornitore.nome)
packs-make-name = Nome
packs-make-licence = Licenza (SPDX)
packs-make-include = Contenuto
packs-make-design =
    { $capsules ->
        [0] Il disegno aperto come modello
        [one] Il disegno aperto come modello, con la sua capsula
       *[other] Il disegno aperto come modello, con le sue { $capsules } capsule
    }
packs-make-style = Il suo stile come preimpostazione
packs-make-materials =
    { $n ->
        [0] I miei materiali calibrati (ancora nessuno)
        [one] Il mio materiale calibrato
       *[other] I miei { $n } materiali calibrati
    }
packs-make-save = Salva .knotpack…
packs-make-saved = Pacchetto «{ $name }» salvato.
packs-make-failed = Impossibile creare il pacchetto: { $msg }
packs-make-bad-id = Dai al pacchetto un ID come tuonome.nodi: minuscole, cifre, _ e - uniti da punti; knot.* è riservato.
packs-make-bad-licence = Indica la licenza come ID SPDX, ad esempio CC0-1.0 o CC-BY-4.0.
packs-make-empty = Scegli cosa mettere nel pacchetto.

## Learning sections

templates-cat-allen = Nodi elementari di Allen
templates-cat-border = Strisce di fregio
templates-cat-other = Altri modelli
corpus-date-circa = circa { $year }
corpus-date-range = { $from }–{ $to }

## Lessons

lesson-steps = Passi della lezione
lesson-step-of = Passo { $n } di { $total }
lesson-step-opened = Passo { $n }: { $title }
lesson-leave = Esci dalla lezione
lesson-locked-size = La dimensione della griglia è fissa in questo passo; puoi mettere rotture.
lesson-locked-breaks = La griglia e le sue rotture sono fisse in questo passo.
lesson-predict-first = Prima fai una previsione: i conteggi compaiono dopo Rivela.
lesson-skip = Salta
lesson-reveal = Rivela
lesson-reveal-disabled = Rispondi a ogni domanda (o saltala) per rivelare
lesson-facts = Che cosa mostra il nodo
lesson-next = Passo successivo
lesson-finish = Termina la lezione
lesson-finished = Lezione completata. Bravo!
lesson-design-missing = Il disegno «{ $id }» di questo passo non è in nessun pacchetto di motivi caricato.
prediction-correct = Hai detto { $guess }; è { $answer }. Giusto!
prediction-off-by = Hai detto { $guess }; è { $answer }.
prediction-skipped = Saltato; è { $answer }.
prediction-not-computable = La risposta non si può calcolare per questo disegno.
edu-count-hidden = numero nascosto fino alla rivelazione
edu-validity-hidden = validità nascosta fino alla rivelazione
edu-counts-after-reveal = Fili, incroci e validità compaiono dopo Rivela
edu-pivot-announce = riga { $r }, colonna { $c }: { $state ->
        [none] nessuna rottura
        [horizontal] rottura orizzontale
       *[vertical] rottura verticale
    }
edu-locked-size = La dimensione della griglia è fissa in questa lezione.
edu-locked-breaks = Le rotture sono fisse in questa lezione.

## Historical corpus

corpus-citation = Citazione
corpus-licence-note = Immagini
corpus-reconstruction = Su questa ricostruzione
corpus-reviewed-by = Verificato sulla fonte da { $name }.
corpus-region-irish = Irlandese
corpus-region-northumbrian = Northumbrico
corpus-region-welsh = Gallese
corpus-region-pictish = Pitto
corpus-region-scottish = Scozzese
corpus-region-other = Altro
corpus-confidence-exact = Esatta
corpus-confidence-close = Vicina
corpus-confidence-schematic = Schematica
corpus-open-read-only = Apri in sola lettura
corpus-open-copy = Apri come copia
corpus-opened-read-only = Aperto in sola lettura: la griglia e le sue rotture sono bloccate. Aprilo come copia per modificarlo.
corpus-opened-copy = Aperto come copia modificabile.

## Lessons in Learning

lessons-title = Lezioni
lessons-note = Percorsi di lezione dai pacchetti di motivi: ogni passo apre un disegno, chiede una previsione, poi rivela. I progressi restano solo su questo dispositivo.
lessons-steps =
    { $n ->
        [one] { $n } passo
       *[other] { $n } passi
    }
lessons-start = Inizia
lessons-resume = Riprendi dal passo { $n }
lessons-reset = Azzera i progressi

## Pack Templates, exercises and the corpus

templates-repeat =
    { $n ->
        [one] ripetizione { $n } cella
       *[other] ripetizione { $n } celle
    }
templates-unverified = non verificato
    .tooltip = Le posizioni delle rotture sono lette dalle figure di Allen e non ancora verificate sulle tavole.
templates-allen-note = Gli otto nodi elementari di J. Romilly Allen (1904) come strisce di griglia con la loro ripetizione, pronti come moduli di fregio. I nodi segnati come non verificati vanno ancora confrontati con le tavole di Allen.
exercises-title = Esercizi
exercises-note = Esercitati con il metodo del grafo: prevedi un numero, oppure cambia il disegno finché Verifica dice che è giusto. I suggerimenti arrivano uno alla volta.
exercises-start = Inizia
exercise-panel = Esercizio
exercise-leave = Esci dall'esercizio
exercise-your-strands = La tua risposta: quanti fili?
exercise-your-crossings = La tua risposta: quanti incroci?
exercise-build-note = Modifica il disegno sull'area di disegno, poi premi Verifica.
exercise-check = Verifica
exercise-hint = Suggerimento ({ $n } di { $total })
exercise-hints = Suggerimenti
exercise-reveal = Mostra la risposta
exercise-correct = Giusto — bravo!
exercise-not-yet = Non ancora. Riprova, o chiedi un suggerimento.
exercise-no-guess = Prima scrivi la tua risposta.
exercise-error = Questo disegno non si può verificare: { $msg }
exercise-answer-strands =
    { $n ->
        [one] La risposta è { $n } filo.
       *[other] La risposta è { $n } fili.
    }
exercise-answer-crossings =
    { $n ->
        [one] La risposta è { $n } incrocio.
       *[other] La risposta è { $n } incroci.
    }
exercise-answer-design = La risposta, disegnata accanto al tuo disegno:
exercise-open-answer = Apri la risposta come copia
exercise-answer-fingerprints = Si accetta qualunque disegno con fili corrispondenti: { $n ->
        [one] { $n } filo
       *[other] { $n } fili
    } con { $passes } passaggi.
exercise-source = Da: { $source }
corpus-title = Corpus storico
corpus-note = Ricostruzioni di intrecci da manoscritti e pietre scolpite, disegnate come disegni — mai fotografie. Ognuna indica la sua fonte e dove si può vedere un'immagine con licenza.
corpus-filter = Filtra per regione

## Worksheets: the printed text, then the dialog

worksheet-title = Nodo celtico: conta i fili
worksheet-answer-key = soluzioni
worksheet-name = Nome
worksheet-class = Classe
worksheet-date = Data
worksheet-prompt-l1 = Unisci i punti con le diagonali e completa la treccia. Quanti fili ci sono?
worksheet-prompt-l2 = Completa gli archi e intreccia sopra-sotto. Conta i fili e scrivi MCD(p, q).
worksheet-prompt-l3 =
    { $target ->
        [one] Metà delle rotture sono segnate. Aggiungi le altre in modo che il nodo abbia { $target } filo. Verifica: fili ≡ MCD + rotture (mod 2).
       *[other] Metà delle rotture sono segnate. Aggiungi le altre in modo che il nodo abbia { $target } fili. Verifica: fili ≡ MCD + rotture (mod 2).
    }
worksheet-level = Livello { $n }
worksheet-grid-size = { $cols } × { $rows } celle
worksheet-check-bar = 10 mm - misura per controllare che la stampa sia a grandezza reale
worksheet-alt-grid = Una griglia di punti di { $cols } per { $rows } celle con passo di { $pitch } mm.
worksheet-answer = Risposta: { $strands }.
worksheet-answer-gcd = Risposta: { $strands }; MCD({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Risposta: { $strands }; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer =
    { $n ->
        [one] Il nodo finito ha { $n } filo, numerato nel disegno.
       *[other] Il nodo finito ha { $n } fili, numerati nel disegno.
    }
worksheet-dialog-title = Scheda
worksheet-open = Scheda…
worksheet-level-label = Livello
worksheet-level-1 = Livello 1: punti
worksheet-level-2 = Livello 2: punti e diagonali
worksheet-level-3 = Livello 3: costruzione e metà delle rotture
worksheet-set = Una serie con tutti e tre i livelli
worksheet-steps = Passi di Bain disegnati
worksheet-pitch = Passo dei punti
worksheet-paper = Carta
worksheet-paper-a4 = A4
worksheet-paper-letter = Letter
worksheet-langs = Lingue
worksheet-answer-key-label = Soluzioni su una pagina a parte
worksheet-dyslexia = Adatta alla dislessia (carta color crema, lettere chiare, spaziatura più ampia)
worksheet-design = Le rotture del livello 3 vengono dal disegno attuale ({ $cols } × { $rows } celle).
worksheet-plait = Il disegno attuale non è una griglia: viene disegnata una treccia della dimensione qui sotto.
worksheet-cols = Colonne
worksheet-rows = Righe
worksheet-download = Scarica PDF
worksheet-print = Stampa
worksheet-pages =
    { $n ->
        [one] { $n } pagina
       *[other] { $n } pagine
    }
worksheet-true-size = Stampa al 100 % («dimensione reale»); la barra di 10 mm lo verifica.
worksheet-pitch-range = Il passo deve essere tra 5 e 25 mm.
worksheet-unsupported = Le schede richiedono una griglia con righe intere.
worksheet-saved = Scheda salvata.
