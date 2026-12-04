(set-logic ALL)
(set-option :timeout 5000)

; One monograph. A payload is an opaque value whose equality represents exact
; equality of the narrative and ordered assertion revision IDs.
(declare-datatypes () ((Entry absent (edition (parent Int) (payload Int)))))
(declare-datatypes () ((Decision published replayed conflict invalid)))

(define-fun decide_publish
  ((stored Entry) (head Int) (expected Int) (body Int) (admissible Bool)) Decision
  (ite ((_ is edition) stored)
    (ite (= stored (edition expected body)) replayed conflict)
    (ite (not (= head expected)) conflict (ite admissible published invalid))))

(define-fun update_history
  ((history (Array Int Entry)) (key Int) (head Int) (expected Int) (body Int)
   (admissible Bool)) (Array Int Entry)
  (ite (= (decide_publish (select history key) head expected body admissible) published)
     (store history key (edition expected body))
     history))

(define-fun update_head
  ((history (Array Int Entry)) (key Int) (head Int) (expected Int) (body Int)
   (admissible Bool)) Int
  (ite (= (decide_publish (select history key) head expected body admissible) published)
       key head))

(declare-const history (Array Int Entry))
(declare-const key Int)
(declare-const other Int)
(declare-const head Int)
(declare-const expected Int)
(declare-const body Int)
(declare-const changed_body Int)

(echo "Earlier revision survives publication")
(push)
(assert ((_ is edition) (select history other)))
(assert (not (= (select (update_history history key head expected body true) other)
                (select history other))))
(check-sat)
(pop)

(echo "A changed request with the same key is rejected")
(push)
(assert (= (select history key) (edition expected body)))
(assert (distinct body changed_body))
(assert (not (= (decide_publish (select history key) head expected changed_body true) conflict)))
(check-sat)
(pop)

(echo "An exact replay succeeds after the head moves")
(push)
(assert (= (select history key) (edition expected body)))
(assert (distinct head expected))
(assert (not (= (decide_publish (select history key) head expected body true) replayed)))
(check-sat)
(pop)

(echo "Invalid references cannot move the head or create an edition")
(push)
(assert (= (select history key) absent))
(assert (= head expected))
(assert (or (not (= (update_head history key head expected body false) head))
            (not (= (update_history history key head expected body false) history))))
(check-sat)
(pop)

(echo "Two fresh requests based on one parent cannot both publish in series")
(push)
(assert (and (distinct key other) (distinct key head)))
(assert (= (select history key) absent))
(assert (= (select history other) absent))
(assert (= head expected))
(assert (= (decide_publish
             (select (update_history history key head expected body true) other)
             (update_head history key head expected body true)
             expected changed_body true)
           published))
(check-sat)
(pop)

(echo "A fresh valid request can publish")
(push)
(assert (= (select history key) absent))
(assert (= head expected))
(assert (= (decide_publish (select history key) head expected body true) published))
(check-sat)
(pop)

(declare-const cursor Int)
(declare-const ordinal Int)

(echo "Strict cursors cannot repeat the last returned ordinal")
(push)
(assert (= ordinal cursor))
(assert (> ordinal cursor))
(check-sat)
(pop)

(echo "Inclusive cursor admits a duplicate")
(push)
(assert (>= ordinal 0))
(assert (= ordinal cursor))
(assert (>= ordinal cursor))
(check-sat)
(pop)
