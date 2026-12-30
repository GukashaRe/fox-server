create table if not exists public.group_blacklist
(
    id                bigserial
        constraint group_blacklist_pk
            primary key,
    record_id         uuid      default uuidv4()       not null
        constraint group_blacklist_pk_2
            unique,
    user_id           bigint                           not null,
    first_record_time timestamp default now()          not null,
    recorder          text      default 'server'::text not null
);

comment on column public.group_blacklist.record_id is '这条记录的标识uid';

comment on column public.group_blacklist.user_id is '黑名单用户的QQ号';

comment on column public.group_blacklist.first_record_time is '首次记录的时间';

comment on column public.group_blacklist.recorder is '记录者，缺省时是server';

alter table public.group_blacklist
    owner to postgres;

create unique index group_blacklist_user_id_uindex
    on public.group_blacklist (user_id);

create table public.access_token
(
    id         bigserial
        constraint access_token_pk
            primary key,
    token_uuid uuid                     default uuidv4()             not null
        unique,
    token      text                     default 'except_token'::text not null,
    not_before timestamp with time zone default now()                not null,
    not_after  timestamp with time zone,
    enabled    boolean                  default false                not null
);

comment on table public.access_token is 'API 访问令牌表（明文存储，注意访问控制）';

comment on column public.access_token.token_uuid is '令牌对外标识';

comment on column public.access_token.token is 'API token 明文；''except_token'' 为哨兵值，校验时抛出意外的 token 错误';

comment on column public.access_token.not_before is '令牌生效时间';

comment on column public.access_token.not_after is '令牌失效时间，NULL 表示永不过期';

comment on column public.access_token.enabled is '是否启用，默认 false 需显式激活';

alter table public.access_token
    owner to postgres;

create unique index access_token_token_uindex
    on public.access_token (token);

