# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — faits expliqués, français. Traduits des modèles anglais
# normatifs ; pgcd = plus grand commun diviseur. Les paramètres sont des
# valeurs brutes : entiers, demis en texte (« 6½ »), clés (`$break` :
# horizontal | vertical ; `$state` : wall-along | wall-across ; `$edge_dir` :
# horizontal | vertical ; `$parity` : even | odd ; booléens `true` | `false`).
# Les lignes imprimées sur les fiches (pgcd de la tresse, parité, comptes)
# évitent ç, œ et les guillemets (police à trait unique de knotwork-fab).

fact-grid-size = { $cols } × { $rows } cases ({ $cols } colonnes, { $rows } lignes) : points primaires { $primary }, points secondaires { $secondary }, pivots { $pivots }.
fact-strands-plait = Une tresse de { $p } × { $q } cases a pgcd({ $p }, { $q }) = { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-annulus = Un anneau de { $p } couronnes × { $q } secteurs a pgcd(2·{ $p }, { $q }) = pgcd({ $twop }, { $q }) = { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-frame = Un cadre de { $p } × { $q } cases, de largeur { $n }, a 2·pgcd(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-frame-half = Un cadre de { $p } × { $q } cases, de largeur { $n }, a pgcd(|{ $p } − { $q }|, 2·{ $n }) = { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-lshape = Une forme en L de { $p } × { $q } cases, de largeur { $n }, a pgcd(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-triangle = Un triangle de { $p } sommets par côté a ⌊({ $p } + 1)/2⌋ = { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-observed = Ce nœud a { $value } { $value ->
        [one] brin
       *[other] brins
    }.
fact-strands-observed-plait = Sans { $breaks ->
        [one] cette rupture
       *[other] ces { $breaks } ruptures
    }, la tresse aurait { $plait ->
        [one] { $plait } brin
       *[other] { $plait } brins
    }.
fact-crossings = Croisements : 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Croisements : { $value }.
fact-regions = Régions : { $value } — { $at_centres } autour des centres de cases et { $at_corners } autour des points d'angle. Elles se colorient en deux couleurs comme un damier.
fact-parity-holds = Contrôle de parité : { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Ici, chaque rupture change le nombre de brins d'exactement un.
fact-parity-holds-sr = Contrôle de parité : { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] vérifié
       *[false] non vérifié
    }. Ici, chaque rupture change le nombre de brins d'exactement un.
fact-parity-na = La règle de parité ne s'applique pas : certaines ruptures longent leur arête (mur le long), donc un basculement peut laisser le nombre inchangé.
fact-max-strands = Une grille de { $p } × { $q } a au plus { $p }·{ $q } = { $value } brins : un anneau dans chaque case.
fact-monolinear-budget = Pour passer de pgcd = { $k } à un seul brin, il faut au moins { $min } ruptures et jamais plus de { $max }.
fact-alternation-theorem = Tout nœud fermé fait uniquement de croisements est alterné : chaque passage dessus est choisi localement d'après le damier, donc rien ne peut échouer globalement.
fact-pass-over-grid = Ce pivot est dans une colonne { $parity ->
        [even] paire
       *[odd] impaire
    }, donc le passage { $diag } est dessus.
fact-pass-over-region = Ce passage est dessus car la région à sa gauche est ombrée.
fact-pass-over-global-flip = Tout inverser est activé : la règle dessus/dessous est inversée partout.
fact-pass-flipped = Ce croisement porte une inversion : son passage dessus est l'inverse de la règle.
fact-break-mapping = Une { $break ->
        [horizontal] rupture horizontale
       *[vertical] rupture verticale
    } devient ici { $state ->
        [wall-along] mur le long
       *[wall-across] mur en travers
    } car l'arête qui la porte est { $edge_dir ->
        [horizontal] horizontale
       *[vertical] verticale
    }.
fact-break-merge = Cette rupture a réuni deux brins en un (−1).
fact-break-split = Cette rupture a séparé un brin en deux (+1).
fact-break-none = Cette rupture a dévié un brin sans changer le nombre (0).
fact-break-predict = Une { $break ->
        [horizontal] rupture horizontale
       *[vertical] rupture verticale
    } ici { $delta ->
        [-1] réunirait deux brins
        [1] séparerait un brin
       *[0] laisserait le nombre inchangé
    }.
fact-validity-alternating = Alterné : chaque brin passe dessus, dessous, dessus, dessous tout du long.
fact-validity-flip = Non alterné : { $count ->
        [one] { $count } croisement porte
       *[other] { $count } croisements portent
    } une inversion, donc un brin y passe deux fois dessus (ou deux fois dessous).
fact-validity-free = Non alterné : le tissage est fixé à la main à { $count ->
        [one] { $count } croisement
       *[other] { $count } croisements
    }.
fact-validity-open = Ouvert : { $count ->
        [one] { $count } brin se termine
       *[other] { $count } brins se terminent
    } par des terminaisons au lieu de se refermer.
fact-validity-termination-parity = Les deux extrémités du brin { $strand } sont à { $passes } passages l'une de l'autre — un nombre impair —, il ne peut donc pas alterner. Déplacez une extrémité d'un passage.
fact-symmetry-reversing = La symétrie miroir copie les ruptures, mais le tissage sort retourné, pas reflété. Utilisez Tout inverser pour l'autre sens.
fact-symmetry-preserving = La rotation et la translation copient exactement les ruptures et le tissage.
fact-known-knot = C'est { $name ->
        [solomons-knot] le nœud de Salomon
        [trefoil] le nœud de trèfle
        [borromean-rings] les anneaux borroméens
       *[seven-four] le nœud 7₄
    }.
fact-strand-detail = Brin { $index } : { $passes } passages ({ $over } dessus, { $under } dessous), { $closed ->
        [true] fermé
       *[false] ouvert
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher & Mellor 2004, théorème { $theorem }
source-gross-tucker = Gross & Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = établi par Knotwork
explain-show-maths = Montrer les maths

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } cases
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n ->
        [one] { $n } croisement
       *[other] { $n } croisements
    }
count-regions = { $n ->
        [one] { $n } région
       *[other] { $n } régions
    }
