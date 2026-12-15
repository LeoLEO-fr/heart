pub(super) fn translate(key: &str) -> &str {
    match key {
        "Settings" => "Ρυθμίσεις",
        "Language" => "Γλώσσα",
        "Theme" => "Θέμα",
        "Dark" => "Σκοτεινή",
        "Light" => "Φωτεινή",
        "Graphics quality" => "Ποιότητα γραφικών",
        "Low" => "Χαμηλή",
        "Medium" => "Μεσαία",
        "High" => "Υψηλή",
        "Original heart and vessels" => "Αρχικά μοντέλα καρδιάς και αγγείων",
        "Reduced Grab3D heart and original vessels" => {
            "Απλοποιημένη καρδιά Grab3D και αρχικά αγγεία"
        }
        "Full Grab3D heart and detailed vessels" => "Καρδιά Grab3D και λεπτομερή αγγεία",
        "Setting applies to this session only" => "Η ρύθμιση ισχύει μόνο για αυτή τη συνεδρία",
        "Right atrium" => "Δεξιός κόλπος",
        "Collects oxygen-poor blood from the body and completes ventricular filling with an atrial contraction." => {
            "Δέχεται αίμα φτωχό σε οξυγόνο από το σώμα. Με τη συστολή του ολοκληρώνει την πλήρωση της δεξιάς κοιλίας."
        }
        "Venae cavae → tricuspid valve" => "Κοίλες φλέβες → τριγλώχινα βαλβίδα",
        "Right ventricle" => "Δεξιά κοιλία",
        "The thinner-walled anterior pump drives blood into the low-pressure pulmonary circulation." => {
            "Το λεπτότερο τοίχωμα της δεξιάς κοιλίας προωθεί το αίμα στην πνευμονική κυκλοφορία χαμηλής πίεσης."
        }
        "Tricuspid → pulmonary valve" => "Τριγλώχινα → πνευμονική βαλβίδα",
        "Left atrium" => "Αριστερός κόλπος",
        "A posterior chamber that receives oxygenated blood from both lungs." => {
            "Βρίσκεται στο πίσω μέρος της καρδιάς και δέχεται οξυγονωμένο αίμα από τους δύο πνεύμονες."
        }
        "Pulmonary veins → mitral valve" => "Πνευμονικές φλέβες → μιτροειδής βαλβίδα",
        "Left ventricle" => "Αριστερή κοιλία",
        "The thick muscular wall generates pressure to send oxygen-rich blood throughout the body." => {
            "Το παχύ μυϊκό τοίχωμα αναπτύσσει την πίεση που απαιτείται για την προώθηση οξυγονωμένου αίματος σε όλο το σώμα."
        }
        "Mitral → aortic valve" => "Μιτροειδής → αορτική βαλβίδα",
        "Tricuspid valve" => "Τριγλώχινα βαλβίδα",
        "Three leaflets close during ventricular systole to prevent backflow to the right atrium." => {
            "Οι τρεις γλωχίνες κλείνουν κατά τη συστολή των κοιλιών και εμποδίζουν την παλινδρόμηση του αίματος στον δεξιό κόλπο."
        }
        "Right atrium → right ventricle" => "Δεξιός κόλπος → δεξιά κοιλία",
        "Mitral valve" => "Μιτροειδής βαλβίδα",
        "Two leaflets separate the left chambers and seal during ventricular contraction." => {
            "Δύο γλωχίνες χωρίζουν τις αριστερές κοιλότητες και κλείνουν στεγανά κατά τη συστολή των κοιλιών."
        }
        "Left atrium → left ventricle" => "Αριστερός κόλπος → αριστερή κοιλία",
        "Pulmonary valve" => "Πνευμονική βαλβίδα",
        "Semilunar cusps allow ejection into the pulmonary trunk and close during relaxation." => {
            "Οι μηνοειδείς γλωχίνες επιτρέπουν την εξώθηση του αίματος στο πνευμονικό στέλεχος και κλείνουν κατά τη χάλαση."
        }
        "Right ventricle → pulmonary trunk" => "Δεξιά κοιλία → πνευμονικό στέλεχος",
        "Aortic valve" => "Αορτική βαλβίδα",
        "Semilunar cusps open during ejection and prevent return of blood from the aorta." => {
            "Οι μηνοειδείς γλωχίνες ανοίγουν κατά την εξώθηση και εμποδίζουν την επιστροφή του αίματος από την αορτή."
        }
        "Left ventricle → aorta" => "Αριστερή κοιλία → αορτή",
        "Right lung" => "Δεξιός πνεύμονας",
        "Three lobes surround a branching vascular bed where oxygen diffuses into blood and carbon dioxide leaves." => {
            "Οι τρεις λοβοί περιβάλλουν ένα αγγειακό δίκτυο όπου το οξυγόνο περνά στο αίμα και το διοξείδιο του άνθρακα απομακρύνεται."
        }
        "Pulmonary artery → pulmonary veins" => "Πνευμονική αρτηρία → πνευμονικές φλέβες",
        "Left lung" => "Αριστερός πνεύμονας",
        "Two lobes with a cardiac notch accommodate the heart. Gas exchange occurs around alveoli." => {
            "Έχει δύο λοβούς και καρδιακή εντομή που αφήνει χώρο για την καρδιά. Η ανταλλαγή αερίων γίνεται στις κυψελίδες."
        }
        "Carries oxygen-poor blood from the right heart into progressively smaller branches around the alveoli." => {
            "Μεταφέρει αίμα φτωχό σε οξυγόνο από τη δεξιά καρδιά σε όλο και μικρότερους κλάδους γύρω από τις κυψελίδες."
        }
        "Right ventricle → lung capillaries" => "Δεξιά κοιλία → πνευμονικά τριχοειδή",
        "Returns oxygenated blood from the gas exchange surface to the left side of the heart." => {
            "Επιστρέφει οξυγονωμένο αίμα από την επιφάνεια ανταλλαγής αερίων στην αριστερή καρδιά."
        }
        "Lung capillaries → left atrium" => "Πνευμονικά τριχοειδή → αριστερός κόλπος",
        "Oxygen diffuses into red cells across the thin alveolar barrier. The gradient here represents net uptake." => {
            "Το οξυγόνο διαχέεται στα ερυθρά αιμοσφαίρια μέσω του λεπτού κυψελιδικού φραγμού. Η αλλαγή χρώματος δείχνει την πρόσληψη οξυγόνου."
        }
        "Pulmonary arteriole → venule" => "Πνευμονικό αρτηρίδιο → φλεβίδιο",
        "Small, thin-walled vessels allow oxygen delivery to tissue. The colour gradient represents net extraction." => {
            "Τα μικρά αγγεία με λεπτά τοιχώματα επιτρέπουν την παροχή οξυγόνου στους ιστούς. Η αλλαγή χρώματος δείχνει την απόδοση οξυγόνου."
        }
        "Systemic arteriole → venule" => "Συστηματικό αρτηρίδιο → φλεβίδιο",
        "Branches from the high-pressure systemic tree. Pulsatile flow delivers oxygen to downstream tissues." => {
            "Κλάδος του αρτηριακού δικτύου υψηλής πίεσης. Η παλμική ροή παρέχει οξυγόνο στους ιστούς."
        }
        "Left ventricle → tissue capillaries" => "Αριστερή κοιλία → τριχοειδή ιστών",
        "Low-pressure return pathway. Tributaries converge to bring oxygen-poor blood back to the right heart." => {
            "Οδός επιστροφής χαμηλής πίεσης. Οι φλεβικοί κλάδοι συγκλίνουν και μεταφέρουν αίμα φτωχό σε οξυγόνο στη δεξιά καρδιά."
        }
        "Tissue capillaries → right atrium" => "Τριχοειδή ιστών → δεξιός κόλπος",
        "Aorta" => "Αορτή",
        "The largest artery receives the left ventricle’s stroke volume. Its elastic wall stretches during ejection and recoils during relaxation." => {
            "Η μεγαλύτερη αρτηρία δέχεται τον όγκο παλμού της αριστερής κοιλίας. Το ελαστικό της τοίχωμα διατείνεται κατά την εξώθηση και επανέρχεται κατά τη χάλαση."
        }
        "Aortic valve → aortic arch" => "Αορτική βαλβίδα → αορτικό τόξο",
        "Aortic arch" => "Αορτικό τόξο",
        "The arch curves over the left main bronchus. Its branches supply the head, neck and arms." => {
            "Το τόξο περνά πάνω από τον αριστερό κύριο βρόγχο. Οι κλάδοι του αιματώνουν την κεφαλή, τον τράχηλο και τα άνω άκρα."
        }
        "Ascending → descending aorta" => "Ανιούσα → κατιούσα αορτή",
        "Superior vena cava" => "Άνω κοίλη φλέβα",
        "This wide vein drains the upper body, including the head and arms. It enters the right atrium from above." => {
            "Η μεγάλη αυτή φλέβα συλλέγει το αίμα από το άνω μέρος του σώματος, την κεφαλή και τα άνω άκρα. Εκβάλλει από πάνω στον δεξιό κόλπο."
        }
        "Brachiocephalic veins → right atrium" => "Βραχιονοκεφαλικές φλέβες → δεξιός κόλπος",
        "Inferior vena cava" => "Κάτω κοίλη φλέβα",
        "The main return vessel below the diaphragm collects blood from the abdomen, pelvis and legs." => {
            "Η κύρια φλέβα κάτω από το διάφραγμα συλλέγει αίμα από την κοιλιά, την πύελο και τα κάτω άκρα."
        }
        "Iliac veins → right atrium" => "Λαγόνιες φλέβες → δεξιός κόλπος",
        "Pulmonary trunk" => "Πνευμονικό στέλεχος",
        "This short vessel leaves the right ventricle and divides into the two pulmonary arteries. It carries oxygen-poor blood." => {
            "Αυτό το βραχύ αγγείο ξεκινά από τη δεξιά κοιλία και διαιρείται στις δύο πνευμονικές αρτηρίες. Μεταφέρει αίμα φτωχό σε οξυγόνο."
        }
        "Pulmonary valve → lung arteries" => "Πνευμονική βαλβίδα → πνευμονικές αρτηρίες",
        "Common carotid artery" => "Κοινή καρωτίδα",
        "A paired artery in the neck. Its internal and external branches supply the brain and the face." => {
            "Μία από τις δύο αρτηρίες του τραχήλου. Οι έσω και έξω κλάδοι της αιματώνουν τον εγκέφαλο και το πρόσωπο."
        }
        "Aortic branches → head and neck" => "Κλάδοι αορτής → κεφαλή και τράχηλος",
        "Left coronary artery" => "Αριστερή στεφανιαία αρτηρία",
        "Right coronary artery" => "Δεξιά στεφανιαία αρτηρία",
        "Arises near the aortic root and feeds the heart muscle itself. These branches lie along the outer surface." => {
            "Εκφύεται κοντά στη ρίζα της αορτής και αιματώνει τον καρδιακό μυ. Οι κλάδοι της πορεύονται στην εξωτερική επιφάνεια της καρδιάς."
        }
        "Aortic root → myocardium" => "Ρίζα αορτής → μυοκάρδιο",
        "Coronary sinus" => "Στεφανιαίος κόλπος",
        "Collects blood from the heart muscle into a common venous channel on the posterior heart." => {
            "Συλλέγει αίμα από τον καρδιακό μυ σε έναν κοινό φλεβικό αγωγό στην πίσω επιφάνεια της καρδιάς."
        }
        "Cardiac veins → right atrium" => "Καρδιακές φλέβες → δεξιός κόλπος",
        "Renal artery" => "Νεφρική αρτηρία",
        "A paired branch of the abdominal aorta that supplies a kidney for oxygen delivery and filtration." => {
            "Ένας από τους δύο κλάδους της κοιλιακής αορτής που παρέχουν αίμα στους νεφρούς για οξυγόνωση και διήθηση."
        }
        "Abdominal aorta → kidney" => "Κοιλιακή αορτή → νεφρός",
        "Femoral artery" => "Μηριαία αρτηρία",
        "A major continuation of the external iliac artery into the thigh. Its branches supply muscles of the lower limb." => {
            "Συνέχεια της έξω λαγόνιας αρτηρίας στον μηρό. Οι κλάδοι της αιματώνουν τους μυς του κάτω άκρου."
        }
        "Iliac artery → lower limb" => "Λαγόνια αρτηρία → κάτω άκρο",
        "Pulmonary arteriole" => "Πνευμονικό αρτηρίδιο",
        "Pulmonary venule" => "Πνευμονικό φλεβίδιο",
        "Arteriole" => "Αρτηρίδιο",
        "Venule" => "Φλεβίδιο",
        "Alveolar capillaries" => "Τριχοειδή κυψελίδων",
        "Tissue capillaries" => "Τριχοειδή ιστών",
        "Distal aortic arch" => "Άπω τμήμα αορτικού τόξου",
        "Descending aorta" => "Κατιούσα αορτή",
        "Azygos vein" => "Άζυγη φλέβα",
        "Intercostal artery" => "Μεσοπλεύρια αρτηρία",
        "Intercostal vein" => "Μεσοπλεύρια φλέβα",
        "Thoracic aorta" => "Θωρακική αορτή",
        "Abdominal aorta" => "Κοιλιακή αορτή",
        "Lumbar artery" => "Οσφυϊκή αρτηρία",
        "Lumbar vein" => "Οσφυϊκή φλέβα",
        "Right pulmonary artery" => "Δεξιά πνευμονική αρτηρία",
        "Right superior pulmonary vein" => "Δεξιά άνω πνευμονική φλέβα",
        "Right inferior pulmonary vein" => "Δεξιά κάτω πνευμονική φλέβα",
        "Left pulmonary artery" => "Αριστερή πνευμονική αρτηρία",
        "Left superior pulmonary vein" => "Αριστερή άνω πνευμονική φλέβα",
        "Left inferior pulmonary vein" => "Αριστερή κάτω πνευμονική φλέβα",
        "Lobar artery" => "Λοβαία αρτηρία",
        "Lobar vein" => "Λοβαία φλέβα",
        "Brachiocephalic trunk" => "Βραχιονοκεφαλικός κορμός",
        "Right brachiocephalic vein" => "Δεξιά βραχιονοκεφαλική φλέβα",
        "Left brachiocephalic vein" => "Αριστερή βραχιονοκεφαλική φλέβα",
        "Internal jugular vein" => "Έσω σφαγίτιδα φλέβα",
        "Cranial artery" => "Κρανιακή αρτηρία",
        "Cranial vein" => "Κρανιακή φλέβα",
        "Facial artery" => "Προσωπική αρτηρία",
        "Facial vein" => "Προσωπική φλέβα",
        "Subclavian artery" => "Υποκλείδια αρτηρία",
        "Subclavian vein" => "Υποκλείδια φλέβα",
        "Axillary artery" => "Μασχαλιαία αρτηρία",
        "Axillary vein" => "Μασχαλιαία φλέβα",
        "Deep brachial artery" => "Εν τω βάθει βραχιόνια αρτηρία",
        "Deep brachial vein" => "Εν τω βάθει βραχιόνια φλέβα",
        "Brachial artery" => "Βραχιόνια αρτηρία",
        "Brachial vein" => "Βραχιόνια φλέβα",
        "Ulnar artery" => "Ωλένια αρτηρία",
        "Ulnar vein" => "Ωλένια φλέβα",
        "Radial artery" => "Κερκιδική αρτηρία",
        "Radial vein" => "Κερκιδική φλέβα",
        "Digital artery" => "Δακτυλική αρτηρία",
        "Digital vein" => "Δακτυλική φλέβα",
        "Fingertip capillaries" => "Τριχοειδή ακροδακτύλων",
        "Renal vein" => "Νεφρική φλέβα",
        "Iliac artery" => "Λαγόνια αρτηρία",
        "Iliac vein" => "Λαγόνια φλέβα",
        "Deep femoral artery" => "Εν τω βάθει μηριαία αρτηρία",
        "Deep femoral vein" => "Εν τω βάθει μηριαία φλέβα",
        "Femoral vein" => "Μηριαία φλέβα",
        "Tibial artery" => "Κνημιαία αρτηρία",
        "Tibial vein" => "Κνημιαία φλέβα",
        "Small cardiac vein" => "Μικρή καρδιακή φλέβα",
        "Great cardiac vein" => "Μεγάλη καρδιακή φλέβα",
        "Coronary branch" => "Στεφανιαίος κλάδος",
        "Cardiac vein" => "Καρδιακή φλέβα",
        "Myocardial capillaries" => "Τριχοειδή μυοκαρδίου",
        "Left ventricular outflow" => "Εκροή αριστερής κοιλίας",
        "Right ventricular outflow" => "Εκροή δεξιάς κοιλίας",
        "Right ventricular inflow" => "Εισροή δεξιάς κοιλίας",
        "Left ventricular inflow" => "Εισροή αριστερής κοιλίας",
        "Ventricular filling" => "Πλήρωση κοιλιών",
        "Atrial systole" => "Κολπική συστολή",
        "Isovolumetric contraction" => "Ισοογκωτική συστολή",
        "Ventricular ejection" => "Εξώθηση αίματος",
        "Isovolumetric relaxation" => "Ισοογκωτική χάλαση",
        "Space" => "Πλήκτρο διαστήματος",
        "Resume" => "Έναρξη",
        "Pause" => "Παύση",
        "Reset simulation" => "Επαναφορά προσομοίωσης",
        "Presentation mode  ·  F" => "Προβολή παρουσίασης  ·  F",
        "Simulation" => "Προσομοίωση",
        "Less  −" => "Λιγότερα  −",
        "More  +" => "Επιπλέον +",
        "Heart rate" => "Καρδιακός ρυθμός",
        "bpm" => "παλ./λεπτό",
        "Stroke volume" => "Όγκος παλμού",
        "mL" => "mL",
        "Vessel diameter" => "Διάμετρος αγγείων",
        "Simulation speed" => "Ταχύτητα προσομοίωσης",
        "Linked controls" => "Συνδεδεμένες ρυθμίσεις",
        "Output via stroke volume" => "Παροχή μέσω όγκου παλμού",
        "L/min" => "L/λεπτό",
        "Velocity via diameter" => "Ταχύτητα μέσω διαμέτρου",
        "cm/s" => "cm/s",
        "Reference systolic" => "Συστολική αναφοράς",
        "mmHg" => "mmHg",
        "Reference diastolic" => "Διαστολική αναφοράς",
        "Reference pressures apply at 72 bpm, 70 mL and 1× diameter." => {
            "Πιέσεις αναφοράς για 72 παλ./λεπτό, 70 mL και διάμετρο 1×."
        }
        "Cardiac output" => "Καρδιακή παροχή",
        "Blood pressure" => "Αρτηριακή πίεση",
        "Aortic velocity" => "Ταχύτητα στην αορτή",
        "Cycle phase" => "Φάση κύκλου",
        "Anatomy" => "Ανατομία",
        "Gas exchange" => "Ανταλλαγή αερίων",
        "Oxygen-rich" => "Πλούσιο σε οξυγόνο",
        "Oxygen-poor" => "Φτωχό σε οξυγόνο",
        "Focus" => "Εστίαση",
        "Locate vessel" => "Εύρεση αγγείου",
        "Microscopy" => "Μικροσκοπία",
        "Heart section" => "Τομή καρδιάς",
        "Lung vessels" => "Αγγεία πνευμόνων",
        "Cells" => "Κύτταρα",
        "Reference anatomy" => "Περιγράμματα οργάνων",
        "ECG" => "ΗΚΓ",
        "PAUSED" => "ΠΑΥΣΗ",
        "LIVE" => "ΖΩΝΤΑΝΑ",
        "P   Atrial depolarization\nQRS   Ventricular depolarization\nT   Ventricular repolarization\nThe trace uses a normalized amplitude." => {
            "P   Εκπόλωση κόλπων\nQRS   Εκπόλωση κοιλιών\nT   Επαναπόλωση κοιλιών\nΗ κυματομορφή έχει κανονικοποιημένο πλάτος."
        }
        "Educational ECG approximation  ·  Non-diagnostic" => {
            "Εκπαιδευτικό ΗΚΓ  ·  Χωρίς διαγνωστική χρήση"
        }
        "Exit" => "Έξοδος",
        "Exit   [F]" => "Έξοδος   [F]",
        "Combined" => "Και οι δύο",
        "Systemic" => "Μεγάλη",
        "Pulmonary" => "Μικρή",
        "Isolate" => "Απομόνωση",
        "Stop following" => "Διακοπή",
        "Follow flow  →" => "Ροή αίματος  →",
        "Longitudinal cutaway   /   Relative cell scale" => {
            "Επιμήκης τομή   /   Σχετική κλίμακα κυττάρων"
        }
        "Zoom in" => "Μεγέθυνση",
        "Zoom out" => "Σμίκρυνση",
        "Recenter" => "Επαναφορά κέντρου",
        "Toggle labels" => "Εμφάνιση ή απόκρυψη ετικετών",
        "Full body" => "Σώμα",
        "Thorax" => "Θώρακας",
        "Heart" => "Καρδιά",
        "Red blood cells    /    Vessel wall" => "Ερυθρά αιμοσφαίρια    /    Αγγειακό τοίχωμα",
        "Drag to orbit   ·   Right-drag to pan   ·   Scroll to zoom" => {
            "Σύρσιμο για περιστροφή   ·   Δεξί κλικ και σύρσιμο για μετακίνηση   ·   Ροδέλα για ζουμ"
        }
        "Pulse Atlas  ·  Cardiovascular Simulator" => {
            "Pulse Atlas  ·  Προσομοιωτής κυκλοφορικού συστήματος"
        }
        "software compute" => "υπολογισμός λογισμικού",
        "CPU" => "CPU",
        "GPU" => "GPU",
        "mm" => "mm",
        "s" => "s",
        "Illustrated diameter" => "Διάμετρος στο μοντέλο",
        "Flow" => "Ροή",
        "aortic reference" => "αναφοράς αορτής",
        "tracers" => "σωματίδια",
        _ => key,
    }
}
