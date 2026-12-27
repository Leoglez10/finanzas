use rusqlite::{Connection, Result};

pub(super) const CURRENT_VERSION: i64 = 18;

pub(super) fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > CURRENT_VERSION {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if version == 0 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE account (id INTEGER PRIMARY KEY, name TEXT NOT NULL, off_budget INTEGER NOT NULL, closed INTEGER NOT NULL, sort_order REAL NOT NULL);
             CREATE TABLE category_group (id INTEGER PRIMARY KEY, name TEXT NOT NULL, is_income INTEGER NOT NULL, sort_order REAL NOT NULL);
             CREATE TABLE category (id INTEGER PRIMARY KEY, name TEXT NOT NULL, hidden INTEGER NOT NULL, sort_order REAL NOT NULL, group_id INTEGER REFERENCES category_group(id) ON DELETE CASCADE);
             CREATE TABLE payee (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE schedule (id INTEGER PRIMARY KEY, name TEXT NOT NULL, amount INTEGER NOT NULL, auto_post INTEGER NOT NULL, completed INTEGER NOT NULL, next_date TEXT, recurrence TEXT, account_id INTEGER REFERENCES account(id) ON DELETE SET NULL, category_id INTEGER REFERENCES category(id) ON DELETE SET NULL, payee_id INTEGER REFERENCES payee(id) ON DELETE SET NULL);
             CREATE TABLE entry (id INTEGER PRIMARY KEY, date TEXT NOT NULL, amount INTEGER NOT NULL, notes TEXT NOT NULL, cleared INTEGER NOT NULL, account_id INTEGER REFERENCES account(id) ON DELETE CASCADE, category_id INTEGER REFERENCES category(id) ON DELETE SET NULL, payee_id INTEGER REFERENCES payee(id) ON DELETE SET NULL, schedule_id INTEGER REFERENCES schedule(id) ON DELETE SET NULL);
             CREATE TABLE budget_amount (id INTEGER PRIMARY KEY, month INTEGER NOT NULL, amount INTEGER NOT NULL, carryover INTEGER NOT NULL, category_id INTEGER REFERENCES category(id) ON DELETE CASCADE, UNIQUE(month, category_id));
             CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE INDEX entry_account_idx ON entry(account_id);
             CREATE INDEX entry_date_idx ON entry(date);
             CREATE INDEX entry_category_date_idx ON entry(category_id, date);
             CREATE INDEX entry_payee_date_idx ON entry(payee_id, date);",

        )?;
        tx.pragma_update(None, "user_version", 1)?;
        tx.commit()?;
    }
    if version < 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS wish (
                id INTEGER PRIMARY KEY, name TEXT NOT NULL, price INTEGER NOT NULL CHECK(price > 0),
                url TEXT NOT NULL, notes TEXT NOT NULL,
                category_id INTEGER REFERENCES category(id) ON DELETE SET NULL,
                reserved INTEGER NOT NULL DEFAULT 0 CHECK(reserved >= 0 AND reserved <= price),
                archived INTEGER NOT NULL DEFAULT 0 CHECK(archived IN (0,1))
            );
            CREATE INDEX IF NOT EXISTS wish_category_idx ON wish(category_id);"
        )?;
        tx.pragma_update(None, "user_version", 2)?;
        tx.commit()?;
    }
    if version < 3 {
        // Goals: a wish can be a trip, an experience or a savings fund, with an optional target date (YYYY-MM-DD).
        let tx = conn.transaction()?;
        tx.execute_batch(
            "ALTER TABLE wish ADD COLUMN kind TEXT NOT NULL DEFAULT 'compra' CHECK(kind IN ('compra','viaje','experiencia','fondo'));
             ALTER TABLE wish ADD COLUMN target_date TEXT;"
        )?;
        tx.pragma_update(None, "user_version", 3)?;
        tx.commit()?;
    }
    if version < 4 {
        // Line items of a goal (flight, hotel…): the goal's price is their sum; paid ones count as progress.
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS wish_item (
                id INTEGER PRIMARY KEY AUTOINCREMENT, wish_id INTEGER NOT NULL REFERENCES wish(id) ON DELETE CASCADE,
                name TEXT NOT NULL, amount INTEGER NOT NULL CHECK(amount > 0),
                paid INTEGER NOT NULL DEFAULT 0 CHECK(paid IN (0,1)), sort_order INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS wish_item_wish_idx ON wish_item(wish_id);"
        )?;
        tx.pragma_update(None, "user_version", 4)?;
        tx.commit()?;
    }
    if version < 5 {
        // Log of every change to a goal's set-aside amount (positive: set aside; negative: released).
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS wish_contribution (
                id INTEGER PRIMARY KEY, wish_id INTEGER NOT NULL REFERENCES wish(id) ON DELETE CASCADE,
                date TEXT NOT NULL, amount INTEGER NOT NULL CHECK(amount <> 0)
            );
            CREATE INDEX IF NOT EXISTS wish_contribution_wish_idx ON wish_contribution(wish_id, date);
            -- Money already set aside opens each goal's history, so the log always adds up to `reserved`.
            INSERT INTO wish_contribution(wish_id, date, amount) SELECT id, date('now', 'localtime'), reserved FROM wish WHERE reserved > 0;"
        )?;
        tx.pragma_update(None, "user_version", 5)?;
        tx.commit()?;
    }
    if version < 6 {
        // The day a goal was completed: archived goals with a date are achievements.
        let tx = conn.transaction()?;
        tx.execute_batch("ALTER TABLE wish ADD COLUMN achieved_date TEXT;")?;
        tx.pragma_update(None, "user_version", 6)?;
        tx.commit()?;
    }
    if version < 7 {
        // Movements tagged with a goal (and optionally one of its line items), to compare spent with planned.
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS wish_entry (
                entry_id INTEGER PRIMARY KEY REFERENCES entry(id) ON DELETE CASCADE,
                wish_id INTEGER NOT NULL REFERENCES wish(id) ON DELETE CASCADE,
                item_id INTEGER REFERENCES wish_item(id) ON DELETE SET NULL
            );
            CREATE INDEX IF NOT EXISTS wish_entry_wish_idx ON wish_entry(wish_id);"
        )?;
        tx.pragma_update(None, "user_version", 7)?;
        tx.commit()?;
    }
    if version < 8 {
        // Credit-card terms (every field optional; rates in basis points, 4500 = 45%) and purchases paid in installments.
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS credit_card (
                account_id INTEGER PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
                credit_limit INTEGER CHECK(credit_limit IS NULL OR credit_limit > 0),
                cut_day INTEGER CHECK(cut_day IS NULL OR cut_day BETWEEN 1 AND 31),
                due_day INTEGER CHECK(due_day IS NULL OR due_day BETWEEN 1 AND 31),
                annual_rate INTEGER CHECK(annual_rate IS NULL OR annual_rate BETWEEN 0 AND 100000),
                min_payment INTEGER CHECK(min_payment IS NULL OR min_payment BETWEEN 0 AND 10000)
            );
            CREATE TABLE IF NOT EXISTS installment (
                id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES account(id) ON DELETE CASCADE,
                name TEXT NOT NULL, total INTEGER NOT NULL CHECK(total > 0), months INTEGER NOT NULL CHECK(months BETWEEN 1 AND 120),
                start_date TEXT NOT NULL, annual_rate INTEGER NOT NULL DEFAULT 0 CHECK(annual_rate BETWEEN 0 AND 100000)
            );
            CREATE INDEX IF NOT EXISTS installment_account_idx ON installment(account_id);"
        )?;
        tx.pragma_update(None, "user_version", 8)?;
        tx.commit()?;
    }
    if version < 9 {
        // How an account looks: a preset icon and color, or the user's own image (stored here, never shipped).
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS account_style (
                account_id INTEGER PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
                icon TEXT, color TEXT, image BLOB, image_type TEXT,
                CHECK((image IS NULL) = (image_type IS NULL))
            );"
        )?;
        tx.pragma_update(None, "user_version", 9)?;
        tx.commit()?;
    }
    if version < 10 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE family_member (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL CHECK(length(trim(name)) > 0)
            );
            CREATE TABLE family_card (
                id INTEGER PRIMARY KEY,
                member_id INTEGER NOT NULL REFERENCES family_member(id) ON DELETE RESTRICT,
                alias TEXT NOT NULL CHECK(length(trim(alias)) > 0),
                UNIQUE(member_id, alias)
            );"
        )?;
        tx.pragma_update(None, "user_version", 10)?;
        tx.commit()?;
    }
    if version < 11 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE family_charge (
                id INTEGER PRIMARY KEY,
                member_id INTEGER NOT NULL REFERENCES family_member(id) ON DELETE RESTRICT,
                entry_id INTEGER UNIQUE REFERENCES entry(id) ON DELETE CASCADE,
                card_id INTEGER REFERENCES family_card(id) ON DELETE RESTRICT,
                external_date TEXT,
                external_name TEXT,
                external_amount INTEGER,
                CHECK((entry_id IS NOT NULL AND card_id IS NULL AND external_date IS NULL AND external_name IS NULL AND external_amount IS NULL)
                   OR (entry_id IS NULL AND card_id IS NOT NULL AND external_date IS NOT NULL AND external_name IS NOT NULL AND external_amount IS NOT NULL AND external_amount > 0))
            );
            CREATE INDEX family_charge_member_idx ON family_charge(member_id);"
        )?;
        tx.pragma_update(None, "user_version", 11)?;
        tx.commit()?;
    }
    if version < 12 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE family_schedule (
                schedule_id INTEGER PRIMARY KEY REFERENCES schedule(id) ON DELETE CASCADE,
                member_id INTEGER NOT NULL REFERENCES family_member(id) ON DELETE RESTRICT,
                card_id INTEGER REFERENCES family_card(id) ON DELETE RESTRICT
            );
            CREATE INDEX family_schedule_member_idx ON family_schedule(member_id);
            CREATE TRIGGER stop_family_schedule_on_account_removal
            AFTER UPDATE OF account_id ON schedule
            WHEN OLD.account_id IS NOT NULL AND NEW.account_id IS NULL
              AND EXISTS(SELECT 1 FROM family_schedule WHERE schedule_id = NEW.id AND card_id IS NULL)
            BEGIN
                UPDATE schedule SET completed = 1, next_date = NULL WHERE id = NEW.id;
            END;"
        )?;
        tx.pragma_update(None, "user_version", 12)?;
        tx.commit()?;
    }
    if version < 13 {
        let tx = conn.transaction()?;
        for table in ["credit_card", "family_card"] {
            tx.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN last_four TEXT
                 CHECK(last_four IS NULL OR (length(CAST(last_four AS BLOB)) = 4
                       AND last_four GLOB '[0-9][0-9][0-9][0-9]'));"
            ))?;
        }
        tx.pragma_update(None, "user_version", 13)?;
        tx.commit()?;
    }
    if version < 14 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            // A transfer is two movements. The triggers keep them in step whoever edits them.
            "CREATE TABLE transfer (
                out_id INTEGER PRIMARY KEY REFERENCES entry(id) ON DELETE CASCADE,
                in_id INTEGER NOT NULL UNIQUE REFERENCES entry(id) ON DELETE CASCADE
            );
            CREATE TRIGGER transfer_delete_pair AFTER DELETE ON transfer
            BEGIN DELETE FROM entry WHERE id IN (OLD.out_id, OLD.in_id); END;
            CREATE TRIGGER transfer_mirror AFTER UPDATE OF amount, date ON entry
            BEGIN
                UPDATE entry SET amount = -NEW.amount, date = NEW.date
                WHERE id = (SELECT in_id FROM transfer WHERE out_id = NEW.id UNION ALL SELECT out_id FROM transfer WHERE in_id = NEW.id)
                  AND (amount <> -NEW.amount OR date <> NEW.date);
            END;
            CREATE TABLE loan (
                account_id INTEGER PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
                principal INTEGER NOT NULL CHECK(principal > 0),
                annual_rate INTEGER NOT NULL DEFAULT 0 CHECK(annual_rate BETWEEN 0 AND 100000),
                monthly_payment INTEGER NOT NULL CHECK(monthly_payment > 0),
                term_months INTEGER CHECK(term_months IS NULL OR term_months BETWEEN 1 AND 600),
                start_date TEXT NOT NULL
            );
            CREATE TABLE investment_value (
                account_id INTEGER NOT NULL REFERENCES account(id) ON DELETE CASCADE,
                date TEXT NOT NULL,
                value INTEGER NOT NULL CHECK(value >= 0),
                PRIMARY KEY (account_id, date)
            );
            ALTER TABLE family_charge ADD COLUMN reimbursed_date TEXT;
            ALTER TABLE family_charge ADD COLUMN reimbursed_entry INTEGER REFERENCES entry(id) ON DELETE SET NULL;
            CREATE TRIGGER family_reimbursement_removed AFTER UPDATE OF reimbursed_entry ON family_charge
            WHEN OLD.reimbursed_entry IS NOT NULL AND NEW.reimbursed_entry IS NULL
            BEGIN UPDATE family_charge SET reimbursed_date = NULL WHERE id = NEW.id; END;"
        )?;
        tx.pragma_update(None, "user_version", 14)?;
        tx.commit()?;
    }
    if version < 15 {
        // Whose an expense paid by a family member is. Without shares it is all the payer's, as before.
        let tx = conn.transaction()?;
        tx.execute_batch(
            "ALTER TABLE family_card ADD COLUMN is_cash INTEGER NOT NULL DEFAULT 0 CHECK(is_cash IN (0,1));
            ALTER TABLE family_charge ADD COLUMN category_id INTEGER REFERENCES category(id) ON DELETE SET NULL;
            -- A share belongs to a charge or to a subscription; without a member it is yours.
            CREATE TABLE family_share (
                id INTEGER PRIMARY KEY,
                charge_id INTEGER REFERENCES family_charge(id) ON DELETE CASCADE,
                schedule_id INTEGER REFERENCES family_schedule(schedule_id) ON DELETE CASCADE,
                member_id INTEGER REFERENCES family_member(id) ON DELETE RESTRICT,
                amount INTEGER NOT NULL CHECK(amount > 0),
                CHECK((charge_id IS NULL) <> (schedule_id IS NULL))
            );
            CREATE UNIQUE INDEX family_share_charge_idx ON family_share(charge_id, COALESCE(member_id, 0)) WHERE charge_id IS NOT NULL;
            CREATE UNIQUE INDEX family_share_schedule_idx ON family_share(schedule_id, COALESCE(member_id, 0)) WHERE schedule_id IS NOT NULL;
            CREATE INDEX family_share_member_idx ON family_share(member_id);"
        )?;
        tx.pragma_update(None, "user_version", 15)?;
        tx.commit()?;
    }
    if version < 16 {
        // What was bought and in which online shop. Beside the movement, like its goal: most have neither.
        // No CHECK on `shop`, so a new one needs no table rebuild; an unknown value reads as not chosen.
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS entry_purchase (
                entry_id INTEGER PRIMARY KEY REFERENCES entry(id) ON DELETE CASCADE,
                product TEXT NOT NULL DEFAULT '', shop TEXT
            );
            CREATE TABLE IF NOT EXISTS logo (name TEXT PRIMARY KEY, image_type TEXT NOT NULL, image BLOB NOT NULL);"
        )?;
        tx.pragma_update(None, "user_version", 16)?;
        tx.commit()?;
    }
    if version < 17 {
        // Widgets the user or an agent made. AUTOINCREMENT: the arrangement names them by id, so an id is never given twice.
        let tx = conn.transaction()?;
        tx.execute_batch("CREATE TABLE IF NOT EXISTS widget (id INTEGER PRIMARY KEY AUTOINCREMENT, spec TEXT NOT NULL);")?;
        tx.pragma_update(None, "user_version", 17)?;
        tx.commit()?;
    }
    if version < 18 {
        // What a family member pays of something of yours; the rest is your part.
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS help (
                id INTEGER PRIMARY KEY,
                member_id INTEGER NOT NULL REFERENCES family_member(id) ON DELETE RESTRICT,
                amount INTEGER NOT NULL CHECK(amount > 0),
                schedule_id INTEGER UNIQUE REFERENCES schedule(id) ON DELETE CASCADE,
                wish_id INTEGER UNIQUE REFERENCES wish(id) ON DELETE CASCADE,
                account_id INTEGER UNIQUE REFERENCES account(id) ON DELETE CASCADE,
                -- Last movement when it was agreed: what reaches a debt later uses it up.
                since_entry INTEGER NOT NULL DEFAULT 0,
                CHECK((schedule_id IS NOT NULL) + (wish_id IS NOT NULL) + (account_id IS NOT NULL) = 1)
            );
            CREATE INDEX IF NOT EXISTS help_member_idx ON help(member_id);"
        )?;
        tx.pragma_update(None, "user_version", 18)?;
        tx.commit()?;
    }
    Ok(())
}
