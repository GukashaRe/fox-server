-- Add migration script here
alter table group_blacklist
    add reason TEXT default '' not null;

