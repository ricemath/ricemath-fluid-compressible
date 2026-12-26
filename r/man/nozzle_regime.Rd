% Made by r/tools/generate.py. Do not edit.
\name{nozzle_regime}
\alias{nozzle_regime}
\alias{nozzle_regime_f32}
\title{nozzle regime}
\description{Tells in which flow state a converging-diverging nozzle works.}
\usage{
nozzle_regime(area_ratio, back_pressure_ratio, k)
nozzle_regime_f32(area_ratio, back_pressure_ratio, k)
}
\arguments{
\item{area_ratio}{The exit area over the throat area. (no unit)}
\item{back_pressure_ratio}{The back pressure over the stagnation pressure. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
}
\value{One integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.}
