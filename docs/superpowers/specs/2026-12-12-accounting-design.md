# Comptabilité — conception

## Intention
Le comptable ne ressaisit plus rien : GStock27 produit, à partir des opérations déjà
enregistrées (ventes, retours, achats, règlements, caisse, coffre, banque, dépenses, commissions,
consignes, stock), une comptabilité en partie double conforme au **SYSCOHADA révisé** (montants en
FCFA, zone OHADA). Demande : « dans les règles de l'art » — écritures équilibrées, chronologiques,
numérotées sans trou, irréversibles une fois la période close, chaque écriture justifiée par sa
pièce.

## Objectifs
- Plan de comptes SYSCOHADA prérempli et modifiable ; affectations (moyens de paiement, caisses,
  coffres, banques, catégories de dépenses…) paramétrables par l'Admin.
- Journaux VE (ventes), AC (achats), CA (caisse et coffres), BQ (banques), OD (opérations
  diverses), une écriture par document, montants exacts (`Decimal`, aucun arrondi).
- Brouillard (période ouverte, calculé à la lecture) puis **clôture mensuelle** qui fige et
  numérote les écritures ; une période close ne change plus jamais.
- Consultation : journal, grand livre (par compte, tiers en auxiliaire), balance ; exports
  Excel et CSV au format d'import standard des logiciels comptables.

## Hors périmètre (v1)
- États financiers SYSCOHADA (bilan, compte de résultat, TAFIRE/tableau des flux), liasse
  fiscale, à-nouveaux et clôture d'exercice : produits par le comptable dans son logiciel.
- TVA (l'application est « TVA non applicable »), immobilisations et amortissements, paie,
  rapprochement bancaire, écritures saisies à la main dans GStock27.
- Valorisation des emballages chez les fournisseurs (quantités seulement aujourd'hui).

## Anti-objectifs
- Une écriture déséquilibrée, ou un total qui diffère d'un centime des opérations source.
- Une période déjà remise au comptable qui change après coup (affectation modifiée, opération
  tardive).
- Ralentir ou fragiliser la caisse : aucune modification des services métier existants.

## Approches
- **A (retenue) : calcul à la lecture, figé à la clôture.** Un `accounting_service` lit les
  tables source (toutes horodatées par le serveur, en ajout seul ou à contre-passation datée) et
  produit les écritures d'une période ; la clôture les recopie dans des tables immuables avec
  numérotation. Aucun service métier touché, historique repris d'office, affectation corrigible
  tant que la période est ouverte.
- B : écriture dans chaque transaction métier — rigoureux mais ~15 services modifiés, reprise
  d'historique séparée, erreur d'affectation figée immédiatement.
- C : export seul sans clôture ni balance — pas « dans les règles de l'art ».

Stock : **inventaire intermittent**, variation mensuelle exacte par dépôt (retenue) plutôt
qu'une écriture de coût par vente (même résultat, deux fois plus de lignes). Granularité : **une
écriture par document** (retenue) plutôt qu'un récapitulatif journalier des ventes comptoir
(traçabilité ticket par ticket ; volume acceptable pour un export).

## Règles comptables

**Date comptable** = horodatage serveur de l'opération (`created_at`, `cancelled_at`,
`closed_at`…) converti dans `BUSINESS_TIMEZONE`. Aucune date n'est saisissable dans
l'application : une opération ne peut donc jamais tomber dans un mois déjà écoulé, et une période
close ne reçoit plus rien. Une vente hors ligne est comptabilisée à sa date de synchronisation
(la date appareil `client_created_at` est reprise dans le libellé).

**Tiers.** Comptes collectifs 411 (clients) et 401 (fournisseurs) avec compte auxiliaire = code
du client / fournisseur (`customers.code`, `suppliers.code`). Ventes anonymes : auxiliaire
`COMPTOIR`.

**Analytique.** Chaque ligne porte le code du dépôt. Comptabilité unique pour l'entreprise.

**Pièce.** Numéro du document source ; pour une vente facturée, le numéro de facture (et l'avoir
pour un retour sur vente facturée). Numéros de comptes uniquement numériques (imports comptables).

**Affectations par défaut** (modifiables ; libellés SYSCOHADA) :

| Rôle | Compte |
|---|---|
| Ventes de marchandises / services vendus | 701 / 706 |
| Achats de marchandises | 601 |
| Variation des stocks de marchandises / Marchandises | 6031 / 31 |
| Clients / Fournisseurs | 411 / 401 |
| Clients, emballages consignés | 4194 |
| Caisse de vente du dépôt (sessions) | 5711nn (nn = rang du dépôt, ex. 571101) |
| Coffre du dépôt | 5712nn |
| Compte bancaire | 5211nn par compte `bank` |
| Encaissements mobile money / carte / virement (en attente de banque) | 5851 / 5852 / 5853 |
| Remboursements hors caisse (retour « autre ») | 4718 |
| Manquants de caisse | 6588 |
| Commissions vendeurs | 6612 |
| Compte d'attente (ajustements, entrées/sorties banque sans contrepartie) | 471 |
| Catégories de dépenses | Loyer 6222, Salaires 661, Carburant 6042, Électricité / eau 605, Transport 6181, Entretien 624, Fournitures 6047, Taxes 641, Divers 658 |

Chaque nouveau dépôt, compte bancaire ou catégorie de dépense reçoit une affectation par défaut
(dérivée ci-dessus, catégorie nouvelle → 658) ; l'Admin la change dans les paramètres.

**Écritures par opération** (D = débit, C = crédit ; « tiers » = 411 + auxiliaire du client de la
vente ou `COMPTOIR`) :

| Opération (source) | Journal | Écriture |
|---|---|---|
| Vente validée (`sales`, à `created_at`) | VE | D tiers `total + deposit_total` ; C 701/706 par nature du produit (Σ `line_total` nets de remise) ; C 4194 `deposit_total` |
| Paiements de la vente (`sale_payments`) | CA / OD | D 5711 espèces nettes (espèces − `change_due`) ; D 5851/5852/5853 par moyen ; C tiers Σ. La part crédit reste au 411 |
| Annulation (`cancelled_at`) | VE + CA | contre-passation exacte de la vente et de ses paiements, à la date d'annulation |
| Retour (`sale_returns`) | VE + CA | D 701/706 part remboursée ; C tiers ; remboursement : espèces D tiers / C 5711, compte client (déjà au 411, rien), autre D tiers / C 4718 |
| Achat (`purchases`) | AC | D 601 total ; C 401 fournisseur |
| Paiement à l'achat / règlement fournisseur (`supplier_ledger` payment) | CA / OD | D 401 ; C 5711 (espèces) ou compte du moyen |
| Règlement client (`customer_ledger` payment) | CA / OD | D 5711 ou compte du moyen ; C 411 client |
| Remboursement de consigne anonyme | CA | D 4194 ; C 5711 |
| Versement de commission (`commission_payouts`) | CA | D 6612 ; C 5711 |
| Ouverture de caisse / apport (`treasury_movements` session_open, cash_in) | CA | D 5711 ; C 5712 |
| Clôture / retrait (session_close, cash_out) | CA | D 5712 ; C 5711 (montant reversé) |
| Manquant à la clôture (`difference < 0`) | CA | D 6588 ; C 5711 `−difference` |
| Versement coffre ↔ banque (`transfer_id`) | BQ | D compte reçu ; C compte versé (une écriture pour les deux jambes) |
| Entrée / sortie / ajustement banque ou coffre (bank_in, bank_out, adjustment) | BQ / CA | compte de trésorerie ↔ 471, libellé = motif |
| Dépense (`expenses`) | CA / BQ | D compte de la catégorie ; C coffre ou banque payeur ; annulation = contre-passation à `cancelled_at` |
| Variation de stock (Σ `stock_movements.value_delta` du mois, par dépôt) | OD | hausse : D 31 / C 6031 ; baisse : D 6031 / C 31 |

Conséquences vérifiables : chaque session de caisse close est soldée au 5711 ; 601 + 6031 = coût
d'achat des marchandises vendues et des pertes du mois ; le solde 411/401 par tiers égale
`customers.balance` / `suppliers.balance` ; le solde 5712/521 égale `treasury_accounts.balance`.

**Excédent de caisse** (`difference > 0`) : l'application ne le verse jamais au coffre ; il
n'est donc pas comptabilisé, mais apparaît dans « Points à vérifier » de la période (session,
montant, note de clôture) pour que le comptable décide.

## Périodes et clôture
- Période = mois civil dans `BUSINESS_TIMEZONE`. Première période = mois de la première opération.
- Période ouverte : brouillard calculé à la lecture, sans numéro, marqué « provisoire ».
- Clôture (Admin, mois terminé dans le fuseau métier, mois précédents clos) :
  calcul, contrôle d'équilibre de chaque écriture et de la période, recopie dans
  `journal_entries` / `journal_lines` (immuables par trigger, comme les factures), numéro continu
  par journal et par exercice `{journal}-{année}-{seq:06}` dans l'ordre chronologique, comptes
  et libellés figés (numéro et intitulé du compte recopiés), auditée `accounting.close`.
  Pas de réouverture.
- Une session de caisse ouverte avant la fin du mois et close après : ses mouvements restent dans
  leurs mois respectifs (dates propres) ; le 5711 peut donc avoir un solde de fin de mois (caisse
  en cours), c'est exact. Aucune condition sur les caisses ouvertes pour clôturer.

## Consultation et exports (Admin)
- **Journal** : période, journal, dépôt ; écritures avec pièce (lien vers le document), lignes.
- **Grand livre** : compte (et auxiliaire), période ; solde d'ouverture = cumul des périodes
  antérieures, mouvements, solde de clôture.
- **Balance** : par compte (option auxiliaires) : solde d'ouverture, débit, crédit, solde final ;
  totaux débit = crédit.
- **Points à vérifier** : excédents de caisse, ajustements au 471, ventes hors ligne avec manque.
- **Exports** : journal en CSV (`;`, UTF-8 avec BOM, montants `1234.5`, une ligne par ligne
  d'écriture : journal, numéro, date, compte, auxiliaire, libellé, pièce, débit, crédit, dépôt) et
  en Excel ; balance et grand livre en Excel/PDF via `export_service`.
- **Paramètres** : plan de comptes (numéro, intitulé, actif ; un compte utilisé dans une période
  close ne se supprime pas, il se désactive) et affectations par rôle / dépôt / compte de
  trésorerie / catégorie de dépense ; modifications auditées.

## Contraintes
- Conventions du dépôt : couches routes → handlers → services → repositories, SQL `&'static str`,
  `Decimal` exact, `AppJson`/`AppQuery`, `#[utoipa::path]` + `openapi.json`, paramètres de chemin
  nommés (`{period}`, `{account_id}`), nouvelle migration, audit dans la transaction.
- Lecture seule sur toutes les tables métier ; aucune modification des services existants.
- Droits : Admin uniquement (comptabilité de l'entreprise, tous dépôts).

## Laissé au constructeur
- Découpage SQL (une requête par source, fusion et tri en Rust) et index éventuels.
- Libellés exacts des écritures (numéro de document + tiers ; motif pour les ajustements).
- Mise en page des écrans (onglets Journal, Grand livre, Balance, Clôtures, Paramètres) dans le
  style existant.

## Choix faits sans l'utilisateur (à vérifier)
- Numéros de comptes par défaut ci-dessus (à valider avec le comptable ; tous modifiables).
- Comptes d'attente 5851/5852/5853 pour mobile money, carte et virement (encaissements comme
  règlements fournisseurs par ces moyens), faute de lien vers la banque dans l'application ;
  l'Admin peut les pointer directement sur un compte 521.
- Excédent de caisse non comptabilisé, signalé à vérifier.
- Vente hors ligne datée à sa synchronisation.
- Pas de réouverture d'une période close.
- Droits Admin seulement.
