#!/usr/bin/env bash
set -e
set -u
set -o pipefail

db=$(mktemp)
trap '{ rm -f -- "$db"; }' EXIT

sqlite3 $db <<'SQL'
CREATE TABLE ids(id);
.import input.txt ids
SQL

expr=$(sqlite3 -list $db <<'SQL'
	select string_agg(id, '*')
	from (
		select count(1) as cnt, id
		from ids
		group by id
		order by cnt desc
		limit 3
	);
SQL
)

printf "pt1: %s = %s\n" $expr $((expr))


expr=$(sqlite3 -list $db <<'SQL'
	select string_agg(id, '*')
        from (
                select count(1) as cnt, id
                from ids
                group by id
		order by cnt asc
		limit 3
        );
SQL
)

printf "pt2: %s = %s\n" $expr $((expr))
