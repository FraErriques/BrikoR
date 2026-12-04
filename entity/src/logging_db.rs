/*

SELECT *
FROM logging.mercurio el
WHERE el.when_time >= CURRENT_DATE - INTERVAL '25 day'
  AND el.when_time < CURRENT_DATE + INTERVAL '1 day'
  and el.row_nature = 'Rust' --'C/C++'
  and function_name = 'main'
  and log_content like '%Pugi%';

select count(*) from logging.mercurio m;

SELECT COUNT(*) FROM era;
SELECT COUNT(*) FROM mercurio;
truncate table mercurio;

SELECT *
FROM mercurio
order by when_time desc
LIMIT 2;

/*