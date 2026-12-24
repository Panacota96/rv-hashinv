> La version de référence est la version anglaise ([quick-guide.md](quick-guide.md)) ; cette traduction la suit.

# Guide rapide

<!-- forge:domain -->
RV HashInv est l'outil d'enregistrement des éléments de preuve de la suite Rakvor. Il lit chaque élément qu'on lui
confie (un fichier, un dossier ou une liste de fichiers) sans le modifier. Il calcule l'empreinte de chaque fichier
avec un ou deux algorithmes, détecte le type réel du fichier d'après ses premiers octets et signale les anomalies :
fichiers vides, extensions qui ne correspondent pas au contenu, programmes sous un autre nom et doublons. Il rédige
des rapports pour l'expert et pour le client, et inscrit chaque action dans un journal d'audit chaîné par empreintes.
Ses constatations sont des **signaux, pas des verdicts** : chacune dit ce qu'elle montre et ce qu'elle ne prouve pas.
Un fichier sans constatation n'est pas prouvé authentique, et une constatation ne montre ni qui a modifié un fichier,
ni quand, ni pourquoi. Cette page couvre les cinq tâches les plus courantes. Le guide complet est
[usage.fr.md](usage.fr.md), et toutes les options figurent dans [usage-cli.md](usage-cli.md) (en anglais, généré à
partir de `--help`).
<!-- /forge:domain -->

```mermaid
flowchart LR
    E[/"Éléments de preuve<br/>fichier, dossier ou liste"/] --> S["1 · scan"]
    E --> SC["2 · scan --case-dir"]
    S --> O[("rakvor-out/<br/>journaux + rapports")]
    SC --> C[("Dossier de l'affaire<br/>registre + journal de l'affaire + exécutions")]
    O --> VL["3 · verify-log"]
    C --> VC["4 · verify-case"]
    O -. "exécution hors ligne" .-> TS["5 · timestamp"]
    TS --> VL
```

## Deux façons de l'utiliser

| Mode | Programme | Quand l'utiliser |
| --- | --- | --- |
| Application de bureau (GUI) | `rv-hashinv-gui.exe` (menu Démarrer : *RV HashInv*) | Windows 10/11. On choisit les éléments et les options dans une seule fenêtre, puis on clique sur **Lancer l'analyse**. |
| Ligne de commande (CLI) | `rv-hashinv.exe` | Scripts, traitements par lots et commandes de vérification (`verify-log`, `verify-case`, `timestamp`). |

Les deux utilisent le même moteur. Avec les mêmes éléments et les mêmes options, ils donnent les mêmes empreintes et
les mêmes constatations, et écrivent les mêmes fichiers.

## Application de bureau : le rôle de chaque bouton

Rien n'est écrit sur le disque avant le clic sur **Lancer l'analyse**. Chaque modification faite avant est gardée
en mémoire, puis inscrite dans le journal d'audit de l'exécution sous forme d'entrée `ui_*` au démarrage.

| Bouton ou case | Ce qu'il fait | Ce qu'il écrit |
| --- | --- | --- |
| **Ajouter des fichiers…** | Ouvre le sélecteur de fichiers de Windows et ajoute les fichiers choisis à la liste des éléments. | `ui_input_added` (une par fichier) |
| **Ajouter un dossier…** | Ajoute un dossier entier. | `ui_input_added` |
| **Ajouter le chemin** | Ajoute le chemin saisi dans la zone voisine (la touche Entrée fait de même). | `ui_input_added` |
| Glisser-déposer | Les fichiers ou dossiers déposés sur la fenêtre sont ajoutés à la liste des éléments, comme avec **Ajouter des fichiers…**. | `ui_input_added` |
| **x** (à côté d'une entrée) | Retire cette entrée de la liste des éléments. | `ui_input_removed` |
| **Inclure les sous-dossiers** | Cochée par défaut : les dossiers sont lus avec leurs sous-dossiers. | `ui_recursive_changed` |
| **Parcourir…** à côté de **Dossier de l'affaire** | Choisit le dossier partagé de l'affaire. Le dossier de sortie devient alors `<affaire>/runs/rv-hashinv/<RUN-ID>` et n'est plus modifiable. | `ui_case_dir_changed` |
| **Parcourir…** à côté de **Dossier de sortie** | Choisit où `logs/` et `reports/` sont écrits (par défaut `rakvor-out`). | Rien avant l'exécution : le dossier utilisé est consigné dans `environment.json` |
| **Horodatage de confiance** : **Le demander (n'envoie qu'une empreinte au serveur)** (case) et **Adresse de la TSA** | Coché par défaut. Demande à l'autorité RFC 3161 de cette adresse d'horodater le journal d'audit. | `ui_timestamp_changed` |
| **Parcourir…** à côté de **Certificat de signature (.p12/.pfx)** | Choisit votre certificat. Chaque rapport PDF est alors signé avec lui. Saisissez le **Mot de passe du certificat** dans le champ en dessous. Le mot de passe reste en mémoire et n'est jamais journalisé. | `ui_signing_certificate_changed` (le chemin seulement) |
| **Lancer l'analyse** | Lance l'exécution avec les réglages affichés. | `ui_start_clicked`, puis toute l'exécution (voir [Dossiers de sortie](#dossiers-de-sortie)) |
| **Annuler** | S'arrête après le fichier en cours de lecture et écrit des rapports partiels. | `item_cancelled`, `run_cancelled` |
| **Ouvrir le rapport** | Ouvre le rapport statistique (`statistics.<LANG>.html`) de l'exécution terminée. | Rien |
| **Ouvrir le dossier des journaux** | Ouvre le dossier `logs/<RUN-ID>` de l'exécution. | Rien |
| **Expert** et **Référence du dossier** (champs de texte) | Le nom de l'expert (par défaut, votre utilisateur Windows) et une référence facultative de l'affaire. | Rien avant l'exécution : l'expert est inscrit dans chaque entrée d'audit et chaque rapport, la référence sur les rapports |
| **ID des éléments** (panneau de résultat) | Après une exécution dans un dossier d'affaire, liste l'ID (E0001…) de chaque élément et son statut. Lecture seule. | Rien |
| **Avertissements** (panneau de résultat) | Liste les erreurs rencontrées pendant l'exécution. Lecture seule. | Rien ici : l'exécution consigne chaque erreur sous `item_error` |

Cet horodatage n'est qualifié au sens d'eIDAS que si l'adresse est celle d'un prestataire de services de
confiance qualifié (QTSP) inscrit sur une liste de confiance de l'UE ; l'adresse par défaut (DigiCert) ne l'est pas.

Les sélecteurs (algorithmes d'empreinte, langue des rapports, langue de l'interface, fiche de traçabilité) sont aussi
consignés : `ui_hash_selection_changed`, `ui_language_changed`, `ui_interface_language_changed` et
`ui_jurisdiction_changed`.

## Aide dans l'application

**Mode d'emploi** ouvre l'aide. Sélectionnez **Fermer** ou appuyez sur Échap pour revenir au formulaire. Sélectionnez **Ouvrir le guide** pour ouvrir le guide rapide installé.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV HashInv

Dresse un inventaire des fichiers et des dossiers en calculant leurs empreintes, en identifiant les types de fichiers d'après leurs octets et en signalant des anomalies comme les extensions incohérentes. Dans un dossier d'affaire, l'application enregistre les éléments dont les empreintes ont été calculées et signale un chemin enregistré si les nouvelles empreintes diffèrent des empreintes enregistrées.

1. Ajoutez des fichiers ou des dossiers à l'aide des sélecteurs Windows, saisissez un chemin et appuyez sur Entrée ou sur Ajouter le chemin, ou déposez des fichiers dans la fenêtre.
2. Pour travailler dans une affaire, renseignez Dossier de l'affaire. Renseignez Référence du dossier pour créer une affaire. Si l'affaire existe déjà et que la liste est vide, l'application examine les chemins du registre.
3. Sélectionnez un ou deux algorithmes de hachage, puis vérifiez la langue des rapports, le dossier de sortie, le nom de l'examinateur et la référence de l'affaire.
4. Choisissez la fiche de chaîne de conservation et réglez l'horodatage. Pour demander la signature des PDF, sélectionnez un fichier PKCS#12 et saisissez son mot de passe s'il en a un.
5. Cliquez sur Lancer l'analyse. Suivez la progression et consultez le rapport statistique et les avertissements. Annuler demande l'arrêt de l'analyse. L'application produit des rapports partiels si elle termine l'écriture des résultats.

| Champ (tel qu'affiché) | Ce qu'il signifie | Obligatoire ? | Quoi saisir | Invalide si |
| --- | --- | --- | --- | --- |
| **Langue de l'interface** | Change la langue de la fenêtre et de l'aide, indépendamment de celle des rapports. | Facultatif (par défaut : English) | Choisissez English, Español ou Français. | - |
| **1. Éléments de preuve** | Fichiers et dossiers à examiner. Si un dossier d'affaire est renseigné et que la liste est vide, l'application utilise les chemins du registre. | Obligatoire | Ajoutez des fichiers ou des dossiers à la liste, ou renseignez un dossier d'affaire. | Sans dossier d'affaire, une liste vide désactive Lancer l'analyse. Si le registre de l'affaire est vide, ajoutez au moins un élément. Un chemin inaccessible ou non pris en charge provoque une erreur à la collecte des entrées. |
| **Ajouter des fichiers…** | Ajoute les fichiers sélectionnés à la liste des éléments. | Bouton | Sous Windows, choisissez un ou plusieurs fichiers dans le sélecteur. | - |
| **Ajouter un dossier…** | Ajoute le dossier sélectionné à la liste des éléments. | Bouton | Sous Windows, choisissez un dossier dans le sélecteur. | - |
| **…ou saisissez / collez un chemin puis Entrée** | Permet de saisir ou de coller le chemin d'un fichier ou d'un dossier. | Facultatif (par défaut : Vide) | Saisissez un chemin, puis appuyez sur Entrée ou cliquez sur Ajouter le chemin. | - |
| **Ajouter le chemin** | Ajoute le chemin saisi à la liste des éléments. | Bouton | Cliquez après avoir saisi un chemin. Si le champ est vide, le bouton est sans effet. | - |
| **x** | Retire une entrée de la liste sans supprimer le fichier ni le dossier. | Bouton | Cliquez sur le x à côté de l'entrée. | - |
| **Inclure les sous-dossiers** | Inclut les sous-dossiers lors de la collecte des fichiers dans un dossier d'entrée. | Facultatif (par défaut : Cochée) | Cochez la case pour inclure les sous-dossiers. Décochez-la pour vous limiter aux fichiers du premier niveau. | - |
| **Dossier de l'affaire** | Rattache l'exécution à une affaire et fixe l'emplacement de sortie. RV Hub peut renseigner ce champ. | Facultatif (par défaut : Vide) | Saisissez un chemin et quittez le champ pour l'appliquer, ou utilisez Parcourir sous Windows. Pour une nouvelle affaire, renseignez aussi Référence du dossier. | Une nouvelle affaire exige un identifiant. Une affaire existante est refusée si son journal ou son registre est invalide, ou si l'identifiant saisi diffère de celui enregistré. |
| **Parcourir…** | Ouvre le sélecteur du dossier d'affaire. | Bouton | Sous Windows, sélectionnez un dossier. | - |
| **2. Algorithmes d'empreinte (1 ou 2)** | Définit les empreintes à calculer pour chaque fichier. Dans une affaire, l'application peut ajouter ou remplacer un algorithme pour comparer les empreintes avec celles du registre. | Obligatoire | Sélectionnez un ou deux algorithmes. La case sha256 est cochée au démarrage. | La dernière case cochée ne peut pas être décochée. Lorsque deux cases sont cochées, les autres sont désactivées. |
| **md5** | Calcule l'empreinte md5 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha1** | Calcule l'empreinte sha1 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha256** | Calcule l'empreinte sha256 de chaque fichier. | Facultatif (par défaut : Cochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha512** | Calcule l'empreinte sha512 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha3-256** | Calcule l'empreinte sha3-256 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **blake3** | Calcule l'empreinte blake3 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **Langue des rapports** | Détermine les langues des statistiques, des analyses techniques et des synthèses. La fiche de chaîne de conservation suit la juridiction. | Facultatif (par défaut : La langue de l'interface) | Choisissez English, Español, Français ou Les trois (EN + ES + FR). | - |
| **Dossier de sortie** | Indique où écrire les journaux et les rapports. Si un dossier d'affaire est renseigné, l'application remplit et verrouille ce champ. | Obligatoire | Sans affaire, saisissez ou sélectionnez un dossier accessible en écriture. La valeur initiale est rakvor-out. | Sans dossier d'affaire, un chemin vide désactive Lancer l'analyse. Un dossier situé dans un dossier de preuves est refusé avant toute écriture. L'exécution échoue si le dossier n'est pas accessible en écriture. |
| **Parcourir…** | Ouvre le sélecteur du dossier de sortie pour une exécution hors affaire. | Bouton | Sous Windows, sélectionnez un dossier. Le bouton est masqué lorsqu'un dossier d'affaire est renseigné. | - |
| **Expert** | Identifie l'examinateur dans le journal d'audit et les rapports. | Facultatif (par défaut : Nom d'utilisateur du système) | Saisissez un nom. Si le champ est vide, l'application reprend le nom d'utilisateur du système. | - |
| **Référence du dossier** | Ajoute la référence de l'affaire aux rapports. Pour une nouvelle affaire, elle est enregistrée dans case.json. | Facultatif (par défaut : Vide (nécessaire uniquement pour créer une affaire)) | Saisissez un identifiant pour créer une affaire. Une affaire existante fournit son identifiant enregistré et refuse un identifiant différent. | Une nouvelle affaire est refusée sans identifiant. Une affaire existante est refusée si l'identifiant saisi diffère de celui enregistré. |
| **Fiche de possession** | Sélectionne la fiche de chaîne de conservation. Pour la Colombie, elle est produite en espagnol et en anglais. Pour la France, elle est produite en français et en anglais. Une affaire existante utilise sa juridiction enregistrée. | Facultatif (par défaut : Colombie (Fiscalía)) | Choisissez Colombie (Fiscalía) ou France (scellé). | - |
| **Horodatage de confiance** | Contacte le serveur de l'adresse de la TSA et demande un horodatage RFC 3161 de la dernière empreinte de la chaîne d'audit (seule une empreinte est envoyée), après les rapports par élément et avant le rapport statistique. | Facultatif (par défaut : Cochée) | Cochez la case pour demander l'horodatage. Décochez-la pour omettre la requête. | - |
| **Adresse de la TSA** | Indique l'adresse à laquelle envoyer la requête d'horodatage. En cas d'échec de la requête, l'horodatage reste en attente et l'exécution peut se poursuivre. | Facultatif (par défaut : http://timestamp.digicert.com) | Saisissez l'adresse HTTP ou HTTPS d'une autorité d'horodatage. Si l'horodatage est coché, une adresse vide désactive Lancer l'analyse ; un schéma non pris en charge laisse l'horodatage en attente. Le champ est modifiable si l'horodatage est activé. | - |
| **Certificat de signature (.p12/.pfx)** | Désigne le fichier PKCS#12 à utiliser pour signer les PDF générés. Le fichier doit contenir une clé privée RSA. | Facultatif (par défaut : Vide (PDF non signés)) | Saisissez le chemin du fichier ou utilisez Parcourir sous Windows. L'application refuse un chemin qui ne mène pas à un fichier. | - |
| **Parcourir…** | Ouvre le sélecteur du fichier de signature PKCS#12. | Bouton | Sous Windows, sélectionnez un fichier .p12 ou .pfx. | - |
| **Mot de passe du certificat** | Permet d'ouvrir le fichier PKCS#12. Le mot de passe reste en mémoire et ne figure jamais dans les journaux. | Facultatif (par défaut : Vide) | Saisissez le mot de passe du fichier s'il en a un. L'exécution échoue si le fichier ne peut pas être ouvert. | - |
| **Lancer l'analyse** | Lance l'analyse. La liste des éléments et les paramètres de l'exécution sont verrouillés pendant le traitement. | Bouton | Cliquez après avoir renseigné un dossier d'affaire ou ajouté au moins un élément et renseigné un dossier de sortie. D'autres contrôles ont lieu après le clic. | - |
| **Annuler** | Demande l'arrêt du calcul des empreintes entre deux fichiers ou blocs. Si l'étape d'écriture des résultats aboutit, l'application produit des rapports partiels à partir des résultats disponibles. | Bouton | Cliquez pendant l'exécution. | - |
| **ID des éléments** | Affiche les identifiants des éléments de l'affaire et le statut enregistré pour les éléments de la liste. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour déplier ou replier la liste lorsque les résultats de l'affaire sont disponibles. | - |
| **Ouvrir le rapport** | Ouvre le rapport statistique HTML dans la première langue de rapport sélectionnée. | Bouton | Cliquez lorsque les résultats d'une exécution terminée ou annulée sont affichés. | - |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Bouton | Cliquez lorsque les résultats d'une exécution terminée ou annulée sont affichés. | - |
| **Avertissements** | Liste les avertissements de l'exécution, notamment l'échec éventuel de la requête d'horodatage. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour replier ou déplier la liste lorsque des avertissements sont présents. | - |

Ce qu'il écrit et affiche:

- Sans affaire, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ contient audit.jsonl, audit.log, hashes.csv et environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ contient statistics.json et statistics.&lt;LANG&gt;.html et statistics.&lt;LANG&gt;.pdf. Chaque élément traité a un sous-dossier items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ contenant technical.json, summary.json, custody.json et les fichiers .&lt;LANG&gt;.html et .&lt;LANG&gt;.pdf correspondants. Les statistiques, les analyses techniques et les synthèses utilisent les langues de rapport sélectionnées. Les fiches de chaîne de conservation utilisent les langues de la juridiction.
- Avec une affaire, ces fichiers sont écrits dans logs/ et reports/ sous &lt;CASE&gt;/runs/rv-hashinv/&lt;RUN-ID&gt;/. L'affaire contient case.json et case-log.jsonl. L'enregistrement d'éléments écrit evidence/registry.json et evidence/registry.csv.
- Si l'horodatage RFC 3161 aboutit, timestamp-&lt;SEQ&gt;.tsr et timestamp-&lt;SEQ&gt;.json sont écrits dans le dossier des journaux. Le numéro de séquence est complété par des zéros pour atteindre au moins cinq chiffres. Si la requête échoue, l'application consigne l'horodatage comme étant en attente et affiche un avertissement.
- La fenêtre indique la progression, les temps de traitement, le nombre de fichiers et d'erreurs, les constats par gravité, les identifiants des éléments de l'affaire s'ils sont disponibles, et les avertissements. Les actions liées à l'aide rejoignent les autres actions de l'interface dans le préambule du journal d'audit de la prochaine exécution.

L'application lit les fichiers de preuve sans les modifier. Les constats décrivent les observations sur les octets lus et les empreintes comparées. Si la vérification du journal réussit, elle n'a détecté aucune entrée modifiée, supprimée ni réordonnée. Pour détecter une troncature ou une réécriture intégrale, il faut un point d'ancrage externe.
<!-- help:end -->

## Tâche 1 : analyser un fichier ou un dossier

1. Vérifiez une fois le programme sur ce poste : `rv-hashinv self-test` doit afficher `PASS` pour chaque algorithme
   (code de sortie 0).
2. Lancez l'analyse sur une copie vérifiée des éléments, jamais sur le support d'origine. Omettez `--no-timestamp`
   quand le poste peut joindre la TSA : l'exécution obtient alors aussi l'horodatage (`timestamp: ok …`).

   ```powershell
   rv-hashinv scan -i D:\evidence -r --hash sha256,md5 --lang es --case CASE-2026-014 --actor "Ana Ruiz" --no-timestamp
   ```

3. Lisez le résumé. Avec les éléments d'exemple, hors ligne (`--no-timestamp`), la commande ci-dessus affiche :

   ```text
   DONE  run 20261125T201247Z-464fbc
     items: 3  bytes: 234  errors: 0  elapsed: 0.1 s
     findings: high 0, medium 1, low 0, info 2
     timestamp: off
     report: rakvor-out\reports\20261125T201247Z-464fbc\statistics.es.html
     logs:   rakvor-out\logs\20261125T201247Z-464fbc
   ```

4. Ouvrez le fichier indiqué par `report:`. Puis, pour chaque élément, ouvrez `technical.<LANG>.html` (pour
   l'expert) ou `summary.<LANG>.html` (pour le client).

**Ce qu'il écrit :** `rakvor-out/logs/<RUN-ID>/` (journal d'audit, `hashes.csv`, `environment.json`) et
`rakvor-out/reports/<RUN-ID>/` (rapport statistique et, par élément, une revue technique, une synthèse et une fiche
de traçabilité).

**Comment lire le résultat :** `DONE` avec le code de sortie 0 signifie qu'il n'y a aucune constatation de gravité
élevée. `DONE (high-severity findings)` avec le code de sortie 3 est un résultat normal pour des éléments de preuve,
pas une erreur : ouvrez les éléments dont le statut est `problem`. Chaque constatation indique ce qu'elle montre et ce
qu'elle ne prouve pas. `timestamp: pending` signifie que l'autorité d'horodatage n'a pas pu être jointe (voir la
tâche 5).

<!-- forge:domain -->
Options de `scan` :

| Option | Ce qu'elle règle |
| --- | --- |
| `--input` (`-i`) | Un fichier ou un dossier à analyser. Répétez-la pour plusieurs. |
| `--input-list` (`-L`) | Un fichier texte avec un chemin par ligne. |
| `--recursive` (`-r`) | Lire aussi les sous-dossiers. |
| `--hash` (`-H`) | Un ou deux parmi md5, sha1, sha256, sha512, sha3-256, blake3 (par défaut sha256). |
| `--out` (`-o`) | Dossier de sortie (par défaut `rakvor-out`). Un dossier situé dans un dossier de preuves est refusé avant toute écriture. |
| `--lang` (`-l`) | Langue des rapports : en, es, fr ou all. |
| `--actor` (`-a`) | Nom de l'expert dans le journal d'audit et les rapports. |
| `--case` (`-c`) | Référence du dossier imprimée sur les rapports. |
| `--progress` (`-p`) | bar, jsonl (un événement JSON par ligne) ou none. |
| `--jurisdiction` (`-j`) | Fiche de traçabilité : co (Colombie) ou fr (France). |
| `--tsa-url` | Autorité RFC 3161 (par défaut `http://timestamp.digicert.com`). |
| `--no-timestamp` | Pas de demande d'horodatage (laboratoires hors ligne). |
| `--sign-cert` | Votre certificat `.p12`/`.pfx` : chaque rapport PDF est signé avec lui. |
| `--sign-pass-env` | La variable d'environnement qui contient son mot de passe (par défaut `RV_SIGN_PASSWORD`). |
| `--case-dir` | Le dossier partagé de l'affaire (tâche 2). |
| `--evidence` (`-E`) | ID des éléments enregistrés à examiner de nouveau (tâche 2). |
<!-- /forge:domain -->

## Tâche 2 : analyser dans un dossier d'affaire

<!-- forge:domain -->
1. Choisissez un dossier pour l'affaire, sur le volume de l'affaire, par exemple `D:\cases\CASE-2026-014`.
2. Lancez l'enregistrement. La première exécution crée l'affaire : indiquez donc `--case` et `--jurisdiction` :

   ```powershell
   rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co -i E:\export -r
   ```

3. Lisez la dernière ligne du résumé :

   ```text
     case:   CASE-2026-014 (intake) registered 3 (new 3), verified 0, mismatched 0, not in registry 0
   ```

4. Plus tard, pour examiner de nouveau certains éléments enregistrés, indiquez leurs ID :
   `rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --evidence E0001,E0002`.

**Ce qu'il écrit :** `case.json` (une seule fois, à la création), `case-log.jsonl`, `evidence/registry.json` et
`.csv` (ID `E0001`, `E0002`, …), et l'exécution dans `runs/rv-hashinv/<RUN-ID>/logs` et `/reports`.

**Comment lire le résultat :** `new` compte les fichiers enregistrés pour la première fois. Un fichier situé à un
chemin déjà enregistré dont le contenu a changé reçoit un nouvel ID et la constatation
`REGISTRY_PATH_CONTENT_CHANGED`. Un code de sortie 3 avant toute lecture signifie que le dossier de l'affaire a échoué
à la vérification : rien n'y a été écrit (exécutez la tâche 4). Le code de sortie 2 signale une erreur d'utilisation,
par exemple un dossier qui appartient à une autre affaire.
<!-- /forge:domain -->

## Tâche 3 : vérifier le journal d'audit d'une exécution

1. Indiquez à `verify-log` le dossier des journaux de l'exécution (ou le fichier `audit.jsonl` qu'il contient) :

   ```powershell
   rv-hashinv verify-log rakvor-out\logs\20261125T201247Z-464fbc
   ```

2. Lisez la sortie :

   ```text
   OK  19 entries, chain intact: rakvor-out\logs\20261125T201247Z-464fbc\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 38 verified of 38 recorded (md5, sha256)
   ```

3. Si l'exécution est horodatée, ajoutez `--tsa-ca <TSA roots.pem>` pour vérifier aussi la chaîne du certificat de
   la TSA à partir des certificats racine publiés par la TSA elle-même.

**Ce qu'il écrit :** rien. Il se contente de lire.

**Comment lire le résultat :** `OK` (code de sortie 0) indique que la vérification n'a détecté aucune entrée modifiée,
supprimée ni réordonnée. Les jetons d'horodatage vérifiés et les empreintes des fichiers de sortie contrôlés
correspondent aux valeurs consignées. `BROKEN` (code de sortie 3) liste un problème par ligne. La ligne `truncation`
indique jusqu'à quelle entrée le journal est couvert. Il faut un point d'ancrage externe pour détecter une
troncature ou une réécriture intégrale, par exemple une empreinte conservée séparément. La révocation du
certificat de la TSA n'est jamais vérifiée.

## Tâche 4 : vérifier une affaire entière

1. Lancez `verify-case` sur le dossier qui contient `case.json` :

   ```powershell
   rv-hashinv verify-case D:\cases\CASE-2026-014 --rehash
   ```

2. Lisez la sortie :

   ```text
   OK  case CASE-2026-014: 4 case-log entries, 3 registered items, 1 runs verified: D:\cases\CASE-2026-014
       outputs: 38 verified of 38 recorded by the runs' audit logs
       re-hashed 3 of 3 registered items: 3 match the registry
       final case-log entry: #4 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Ce qu'il écrit :** rien. Il se contente de lire.

**Comment lire le résultat :** `OK` (code de sortie 0) signifie que le journal de l'affaire, le registre des
éléments, le journal d'audit de chaque exécution et les sorties consignées sont intacts. Les avertissements (par
exemple une exécution encore en cours) sont affichés mais ne font pas échouer la vérification. `--rehash` relit chaque
fichier enregistré ; un fichier inaccessible depuis ce poste est un avertissement. Un fichier qui diffère du registre
est un problème. Un dossier d'exécution que le journal de l'affaire n'annonce pas, ou une exécution terminée
dont la fin y manque, est aussi un problème. Les éléments enregistrés sur un chemin réseau sont nommés, pas ouverts,
sauf si vous ajoutez `--allow-network-paths` : ce chemin a été écrit par la personne qui a créé l'affaire. Ajoutez
`--tsa-ca <fichier de CA>` pour vérifier aussi qui a émis les horodatages ; sans lui, c'est un avertissement. `BROKEN` (code de sortie 3) liste chaque vérification échouée. Le code de sortie 1 signifie que le
dossier n'est pas un dossier d'affaire (pas de `case.json`).

## Tâche 5 : ajouter l'horodatage après un travail hors ligne

1. Hors ligne, lancez l'analyse comme d'habitude, ou avec `--no-timestamp` (ou `RV_NO_TIMESTAMP=1`) pour qu'aucune
   demande ne soit envoyée. Sans `--no-timestamp`, le résumé affiche `timestamp: pending`.
2. Une fois le réseau revenu, horodatez le dossier des journaux de l'exécution :

   ```powershell
   rv-hashinv timestamp rakvor-out\logs\20261125T181941Z-86dd6e
   ```

3. Lisez le résultat : `OK  timestamp 2026-11-25T18:20:10Z by <TSA> covers entry #20`. Utilisez `--tsa-url` pour
   choisir une autre autorité, et `--actor` pour nommer l'expert dans la nouvelle entrée d'audit.
4. Exécutez la tâche 3 sur le même dossier. Elle affiche maintenant la ligne d'horodatage et `TSA signature valid`.

**Ce qu'il écrit :** `timestamp-<SEQ>.tsr` (le jeton RFC 3161) et `timestamp-<SEQ>.json` dans le dossier des
journaux, et l'entrée `timestamp_obtained` dans `audit.jsonl`.

**Comment lire le résultat :** le code de sortie 0 signifie que l'horodatage a été obtenu et consigné. Le code de
sortie 1 signifie que l'autorité n'a pas pu être jointe ; rien n'a changé, réessayez plus tard. Le code de sortie 3
signifie que le journal est absent ou rompu ; aucun horodatage n'est ajouté à un journal dont la chaîne est rompue. L'horodatage prouve à
quel moment le journal existait, pas que les éléments de preuve sont authentiques.

## Autres commandes

| Commande | Ce qu'elle fait |
| --- | --- |
| `rv-hashinv self-test` | Vérifie chaque algorithme d'empreinte avec des valeurs de test publiées. |
| `rv-hashinv update-check` | Indique si une version plus récente est publiée. Elle ne fait que prévenir : rien n'est téléchargé. `RV_NO_UPDATE_CHECK=1` la désactive. |
| `rv-hashinv describe --json` | Affiche la description de l'outil pour RV Hub. Elle ne lit ni n'écrit rien. |

## Codes de sortie

| Code | Signification | Renvoyé par |
| --- | --- | --- |
| 0 | Terminé ; aucune constatation de gravité élevée (commandes de vérification : tout ce qui est vérifié est intact). | toutes les commandes |
| 1 | Erreur d'exécution : entrée introuvable, sortie non inscriptible, journal de l'affaire verrouillé, TSA injoignable (`timestamp` seulement ; `scan` affiche `timestamp: pending` et continue), dossier qui n'est pas une affaire, self-test en échec, ou vérification de mise à jour impossible. | `scan`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Erreur d'utilisation : option inconnue, valeur incorrecte, plus de deux algorithmes, dossier d'une autre affaire. | toutes les commandes (option inconnue) ; `scan` |
| 3 | Au moins une constatation de gravité élevée, un journal rompu ou tronqué, une vérification de l'affaire échouée, ou (pour `update-check`) une version plus récente. | `scan`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Annulé avec Ctrl+C : des rapports partiels sont écrits et l'annulation figure dans le journal d'audit. | `scan` |

## Dossiers de sortie

```mermaid
flowchart TB
    OUT["--out (par défaut rakvor-out)"] --> L["logs/&lt;RUN-ID&gt;/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    OUT --> R["reports/&lt;RUN-ID&gt;/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-nom/<br/>technical · summary · custody"]
    CASE["--case-dir AFFAIRE"] --> CJ["case.json · case-log.jsonl"]
    CASE --> EV["evidence/registry.json · registry.csv"]
    CASE --> RUN["runs/rv-hashinv/&lt;RUN-ID&gt;/<br/>logs/ + reports/"]
```

Sans `--case-dir`, chaque exécution crée `logs/<RUN-ID>/` et `reports/<RUN-ID>/` dans `--out` (par défaut
`.\rakvor-out`, relatif au dossier courant). Avec `--case-dir`, ils vont dans `<AFFAIRE>/runs/rv-hashinv/<RUN-ID>/`.
Conservez le dossier des journaux avec les rapports : c'est la preuve de ce qui a été fait.
