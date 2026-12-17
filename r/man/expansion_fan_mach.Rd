% Made by r/tools/generate.py. Do not edit.
\name{expansion_fan_mach}
\alias{expansion_fan_mach}
\alias{expansion_fan_mach_f32}
\title{expansion fan mach}
\description{Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.}
\usage{
expansion_fan_mach(gamma, mach, turn)
expansion_fan_mach_f32(gamma, mach, turn)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the Mach number before the corner. It is finite and at least 1.}
\item{turn}{(radian): the angle of the corner. It is finite and at least 0.}
}
\value{The Mach number after the corner (no unit).}
